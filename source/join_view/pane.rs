//! Join Parts on the right: the parts in order, dragged to move them, Add parts, the caution tape's
//! note on parts that do not match, the frame rate choice, and the bar back to Split Parts.

use super::add::{AddAction, add_row};
use super::*;

impl App {
    pub(crate) fn join_pane(&mut self, ui: &mut egui::Ui, p: &Palette) {
        // Add parts' most, from the whole pane, so nothing above it moves it
        let cap = (ui.max_rect().height() * 0.4).max(120.0);
        self.split_bar(ui, p);
        let total = self.join.total();
        let bytes: f64 = self.join.pieces.iter().filter_map(|x| self.index_of(x.video).map(|i| (x, &self.videos[i]))).map(|(x, v)| v.bytes as f64 * x.length().seconds() / v.duration().seconds().max(1e-9)).sum();
        let (count, summary) = if self.join.is_empty() { (String::new(), t!("join-nothing")) } else { (self.join_count(), t!("join-summary", length = self.jfmt(total), size = size_text(bytes as u64))) };
        pane_head(ui, p, &t!("join-title"), &count, &summary);
        self.status_box(ui, p, JobKind::Join);

        // where the joined file goes, and its name
        let file = self.join_source().map(|_| self.join_file());
        let p2 = *p;
        self.save_to(ui, p, "join-foot", self.join_folder(), move |ui| {
            if let Some(file) = file {
                let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let cut = name.rfind("-joined").unwrap_or(name.len());
                let shown = look::fit_middle(ui, &name[..cut], &name[cut..], &look::regular(12.0), ui.available_width());
                ui.label(RichText::new(shown).font(look::regular(12.0)).color(p2.ink)).on_hover_text(crate::files::shown(&file));
            } else {
                // the name's line kept while the join is empty, so adding the first part moves
                // nothing above Save to
                ui.label(RichText::new(" ").font(look::regular(12.0)));
            }
        });

        let mismatches = self.join_mismatches();
        let at = self.selected();
        let idle = self.job.is_none();
        let mut go = None;
        let mut remove = None;
        let mut menu = None;
        let mut add = None;
        let mut take_out = None;
        let mut dropped = None;
        let mut moved = None;
        let mut row_drag = self.jview.row_drag;
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();

        // Add parts, a region of its own above Save to: its buttons stay where they are while the
        // list above grows (a list that reflows loses the place of the parts still to add)
        // its height is its heading and its parts, up to the cap, measured each frame; a change
        // (a video opened or closed, the window resized) lays the frame out again before it shows
        let key = egui::Id::unique("join-add-height");
        let height = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(cap);
        let need = egui::Panel::bottom("join-add").resizable(false).exact_size(height).frame(Frame::new().fill(p.surface)).show(ui, |ui| {
            let top = ui.max_rect();
            ui.painter().hline(top.x_range(), top.top() + 0.5, Stroke::new(1.0, p.line));
            section(ui, p, &t!("join-add-parts"));
            let head = ui.cursor().top() - top.top();
            let list = egui::ScrollArea::vertical().id_salt("join-add-list").max_height(cap).auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for v in &self.videos {
                    match add_row(ui, p, v, &self.join, idle) {
                        Some(AddAction::Add(piece)) => add = Some(piece),
                        Some(AddAction::Remove(piece)) => take_out = Some(piece),
                        None => {}
                    }
                }
            });
            (head + list.content_size.y.min(cap)).ceil()
        });
        if (need.inner - height).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(key, need.inner));
            ui.ctx().request_discard("Add parts changed its height");
            ui.ctx().request_repaint();
        }

        let mut list = egui::ScrollArea::vertical().id_salt("join-list").auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded);
        if std::mem::take(&mut self.jview.to_top) {
            list = list.vertical_scroll_offset(0.0);
        }
        let to_end = std::mem::take(&mut self.jview.to_end);
        list.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.match_note(ui, p, &mismatches);
            section(ui, p, &t!("join-in-order"));
            if self.join.is_empty() {
                Frame::new().inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
                    ui.label(RichText::new(t!("join-empty-help")).font(look::regular(13.0)).color(p.muted));
                });
            }
            let mut rects = Vec::new();
            let count = self.join.len();
            for (i, piece) in self.join.pieces.iter().enumerate() {
                let Some(vi) = self.index_of(piece.video) else { continue };
                let v = &self.videos[vi];
                let off = mismatches.get(i).is_some_and(Option::is_some);
                let note = self.join.retimed(i).then(|| t!("join-retimed", rate = v.fps_text(), speed = speed_number(self.join.speed(i))));
                let (r, response, x) = join_row(ui, p, v, piece, i + 1, &self.piece_length_text(i), note, at == Some(i), off, idle);
                rects.push(r);
                if to_end && i + 1 == count {
                    response.scroll_to_me(Some(Align::Max));
                }
                if idle {
                    response.context_menu(|ui| {
                        if let Some(what) = row_menu(ui, i + 1, count) {
                            menu = Some((i, what));
                        }
                    });
                }
                if response.clicked() {
                    go = Some(i);
                }
                if x {
                    remove = Some(i);
                }
                if response.drag_started() && idle {
                    row_drag = Some(i);
                }
                if response.drag_stopped()
                    && let Some(from) = row_drag.take()
                    && let Some(q) = response.interact_pointer_pos()
                {
                    dropped = Some((from, q.y));
                }
            }
            // a row being dragged: where it lands
            if row_drag.is_some()
                && let Some(q) = ui.input(|i| i.pointer.interact_pos())
                && !rects.is_empty()
            {
                let gap = rows_gap(&rects, q.y);
                let y = if gap < rects.len() { rects[gap].top() } else { rects[rects.len() - 1].bottom() };
                let x = rects[0].x_range();
                ui.painter().rect_filled(Rect::from_min_max(pos2(x.min, y - 2.0), pos2(x.max, y + 2.0)), 2.0, p.accent);
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            // the gap is known once every row is laid out
            moved = dropped.map(|(from, y)| (from, rows_gap(&rects, y)));
        });
        self.jview.row_drag = row_drag;
        let n = self.join.len();
        if let Some((from, gap)) = moved {
            self.move_to_gap(from, gap);
        } else if let Some(i) = remove {
            self.press(Command::JoinRemove { place: Some(i + 1) });
        } else if let Some((i, what)) = menu {
            self.remove_places(match what {
                RowMenu::This => vec![i + 1],
                RowMenu::Before => (1..=i).collect(),
                RowMenu::After => (i + 2..=n).collect(),
                RowMenu::All => (1..=n).collect(),
            });
        } else if let Some(i) = go {
            self.pause();
            self.press(Command::PlaySeek { at: At::Time(self.join.start_of(i)) });
        }
        if let Some(piece) = add {
            self.press(Command::JoinAdd { video: piece.video, part: piece.part });
            self.jview.to_end = true;
        }
        if let Some(piece) = take_out {
            let places = self.join.pieces.iter().enumerate().filter(|(_, x)| (x.video, x.start, x.end) == (piece.video, piece.start, piece.end)).map(|(k, _)| k + 1).collect();
            self.remove_places(places);
        }
    }

    /// Takes the parts at `places` (from 1) out of the join, the last first so that the others
    /// keep their places.
    fn remove_places(&mut self, mut places: Vec<usize>) {
        places.sort_unstable();
        for place in places.into_iter().rev() {
            self.press(Command::JoinRemove { place: Some(place) });
        }
    }

    /// Above the list: what each part that does not match differs in (the caution tape says that
    /// it does not), or, when the parts were recorded at different frame rates, the rate the joined
    /// video plays at and what that does to each part; otherwise that every part matches.
    pub(super) fn match_note(&mut self, ui: &mut egui::Ui, p: &Palette, mismatches: &[Option<String>]) {
        let n = self.join.len();
        if n == 0 {
            return;
        }
        let note = |ui: &mut egui::Ui, text: String| {
            Frame::new().fill(p.tint).corner_radius(6).inner_margin(Margin::symmetric(12, 8)).outer_margin(Margin { left: 16, right: 16, top: 0, bottom: 8 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(text).font(look::regular(12.0)).color(p.ink));
            });
        };
        ui.add_space(12.0);
        let mut said = Vec::new();
        for (i, why) in mismatches.iter().enumerate().filter_map(|(i, m)| m.as_ref().map(|m| (i, m))) {
            let piece = self.join.pieces[i];
            let name = colours::name(piece.video, piece.part);
            if !said.contains(&name) {
                note(ui, t!("join-mismatch-note", why = why.as_str()));
                said.push(name);
            }
        }
        if !said.is_empty() {
            return;
        }
        let (describe, but_rate) = {
            let formats: Vec<Option<&Format>> = self.join.pieces.iter().map(|x| self.index_of(x.video).map(|i| &self.videos[i].movie.format)).collect();
            let r = reference(&formats);
            (r.map(Format::describe).unwrap_or_default(), r.map(Format::describe_but_rate).unwrap_or_default())
        };
        let Some(frame) = self.join.frame else {
            note(ui, if n == 1 { t!("join-one", format = describe) } else { t!("join-match", count = n, format = describe) });
            return;
        };
        // the frame rate of the joined video: the lowest or highest of the parts', or another
        let fps = |f: Tick| crate::join::fps_text(1.0 / f.seconds().max(1e-9));
        let (lowest, highest) = (self.join.pieces.iter().map(|x| x.frame).max().unwrap_or(frame), self.join.pieces.iter().map(|x| x.frame).min().unwrap_or(frame));
        Frame::new().outer_margin(Margin { left: 16, right: 16, top: 0, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.label(RichText::new(t!("join-rate-title")).font(look::semibold(12.0)).color(p.ink));
            ui.horizontal(|ui| {
                let options = [t!("rate-lowest", rate = fps(lowest)), t!("rate-highest", rate = fps(highest)), t!("rate-custom")];
                let options: Vec<&str> = options.iter().map(String::as_str).collect();
                let chosen = match self.settings.join_rate {
                    RateChoice::Lowest => 0,
                    RateChoice::Highest => 1,
                    RateChoice::Custom => 2,
                };
                let wide = if self.settings.join_rate == RateChoice::Custom { 0.0 } else { ui.available_width() };
                if let Some(c) = look::segmented_to(ui, egui::Id::unique("join-rate"), &options, chosen, wide, &["join.rate.lowest", "join.rate.highest", "join.rate.custom"]) {
                    self.press(Command::JoinRate { rate: [RateChoice::Lowest, RateChoice::Highest, RateChoice::Custom][c], fps: None });
                }
                if self.settings.join_rate == RateChoice::Custom {
                    let mut fps = self.settings.custom_fps;
                    let r = ui.add(egui::DragValue::new(&mut fps).range(1.0..=240.0).speed(0.1).max_decimals(3).suffix(format!(" {}", t!("unit-fps"))));
                    let name = t!("rate-custom-name");
                    ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name.as_str()));
                    look::element(ui, "join.rate.fps", name, &r, true);
                    if fps != self.settings.custom_fps {
                        self.press(Command::JoinRate { rate: RateChoice::Custom, fps: Some(fps) });
                    }
                }
            });
        });
        // what that does to each part recorded at another rate
        let target = fps(frame);
        let mut groups: Vec<(String, String, Vec<String>)> = Vec::new();
        for (i, piece) in self.join.pieces.iter().enumerate().filter(|&(i, _)| self.join.retimed(i)) {
            let key = (fps(piece.frame), speed_number(self.join.speed(i)));
            let name = colours::name(piece.video, piece.part);
            match groups.iter_mut().find(|g| (&g.0, &g.1) == (&key.0, &key.1)) {
                Some(g) => g.2.push(name),
                None => groups.push((key.0, key.1, vec![name])),
            }
        }
        let mut text = t!("join-retime-lead", count = n, format = but_rate);
        for (rate, speed, names) in groups {
            let group = t!("join-retime-group", count = names.len(), list = language::list(&names), rate = rate, target = target.as_str(), speed = speed);
            text = t!("next-sentence", text = text, next = group);
        }
        note(ui, text);
    }

    /// The joined video's frame rate, from the setting and the parts' rates; when it changes the
    /// playhead stays on the same frame.
    pub(crate) fn follow_join_rate(&mut self) {
        let frame = self.join.frame_for(self.settings.join_rate, self.settings.custom_fps);
        if frame == self.join.frame {
            return;
        }
        self.pause_join();
        let at = self.join.at(self.jpos).map(|(i, off)| (i, self.join.source(i, off)));
        self.join.frame = frame;
        if let Some((i, src)) = at {
            self.jpos = self.join.start_of(i) + self.join.joined(i, src);
            self.time_text = self.jfmt(self.jpos);
        }
    }

    /// What the caution tape says in Join mode, and what a screen reader hears for it: a part
    /// that does not match first (Export waits for it), then parts at different frame rates.
    pub(crate) fn notice(&self) -> Option<(String, String)> {
        if self.mode != Mode::Join || self.join.is_empty() {
            return None;
        }
        let mut names: Vec<String> = Vec::new();
        for (i, m) in self.join_mismatches().iter().enumerate() {
            let piece = self.join.pieces[i];
            let name = colours::name(piece.video, piece.part);
            if m.is_some() && !names.contains(&name) {
                names.push(name);
            }
        }
        let (text, action) = if names.is_empty() {
            let frame = self.join.frame?;
            let which = match self.settings.join_rate {
                RateChoice::Lowest => "lowest",
                RateChoice::Highest => "highest",
                RateChoice::Custom => "custom",
            };
            (t!("tape-rates", which = which, rate = crate::join::fps_text(1.0 / frame.seconds().max(1e-9))), t!("tape-rates-action"))
        } else {
            (t!("tape-mismatch", count = names.len(), list = language::list(&names)), t!("tape-show", name = names[0].as_str()))
        };
        (self.tape_hidden.as_ref() != Some(&text)).then(|| (text.clone(), t!("full-stop", text = text.as_str(), next = action)))
    }

    /// The caution tape chosen: the first part that does not match, or the frame rate choice.
    pub(crate) fn tape_clicked(&mut self) {
        match self.join_mismatches().iter().position(Option::is_some) {
            Some(i) => {
                self.pause();
                self.jgo(i, Tick::ZERO);
            }
            None => self.jview.to_top = true,
        }
    }

    /// The Split Parts bar at the top of Join Parts: the video Split mode shows; a click goes back.
    pub(super) fn split_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(v) = self.video() else { return };
        let number = v.number;
        let (stem, ext) = v.stem_and_ext();
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        let name = t!("split-bar-name", number = number);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        look::element(ui, "mode.split", &name, &response, true);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, if response.hovered() { p.tint } else { p.raised });
        painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.control_line));
        let left = rect.left() + 16.0;
        painter.text(pos2(left, rect.top() + 8.0), Align2::LEFT_TOP, t!("split-title"), look::semibold(14.0), p.ink);
        let chip = colours::label(&painter, pos2(left, rect.top() + 38.0), number, None, false, p.ink);
        let shown = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::regular(12.0), (rect.right() - 48.0 - chip.right() - 8.0).max(8.0));
        painter.text(pos2(chip.right() + 8.0, rect.top() + 38.0), Align2::LEFT_CENTER, shown, look::regular(12.0), p.muted);
        look::icon(&painter, Icon::Down, pos2(rect.right() - 24.0, rect.center().y), 16.0, p.muted);
        look::focus_ring(ui, &response, rect.shrink(3.0), 4.0);
        if response.on_hover_text("J").clicked() {
            self.press(Command::Mode(Mode::Split));
        }
    }
}

/// A row of the join list: the grip, the label, the file, length and range, and Remove. Returns
/// the row, its response and whether Remove was clicked.
#[allow(clippy::too_many_arguments)]
pub(super) fn join_row(ui: &mut egui::Ui, p: &Palette, v: &crate::video::Video, piece: &Piece, place: usize, length: &str, note: Option<String>, current: bool, off: bool, idle: bool) -> (Rect, egui::Response, bool) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), if idle { Sense::click_and_drag() } else { Sense::click() });
    let label = colours::name(piece.video, piece.part);
    let row_name = t!("join-row-name", label = label.as_str(), length = length);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &row_name));
    look::element(ui, format!("join.row.{place}"), row_name, &response, true);
    let painter = ui.painter();
    if current {
        painter.rect_filled(rect, 0.0, p.selected);
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, p.hover);
    }
    if current || off {
        painter.rect_filled(Rect::from_min_size(rect.min, vec2(4.0, rect.height())), 0.0, if off { p.attn } else { p.accent });
    }
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.line));
    look::icon(painter, Icon::Grip, pos2(rect.left() + 16.0, rect.center().y), 16.0, p.muted);
    let chip = colours::label(painter, pos2(rect.left() + 32.0, rect.center().y), piece.video, Some(piece.part), false, p.ink);
    let x_rect = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(24.0, 24.0));
    let left = chip.right() + 8.0;
    let right = x_rect.left() - 8.0;
    let lg = painter.layout_no_wrap(length.to_owned(), look::mono(12.0), p.ink);
    let (stem, ext) = v.stem_and_ext();
    let name = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::regular(12.0), (right - left - lg.size().x - 8.0).max(8.0));
    painter.text(pos2(left, rect.top() + 8.0), Align2::LEFT_TOP, name, look::regular(12.0), p.ink);
    painter.galley(pos2(right - lg.size().x, rect.top() + 8.0), lg, p.ink);
    let range = if off { t!("join-row-facts", width = v.movie.width, height = v.movie.height, rate = v.fps_text()) } else { note.unwrap_or_else(|| format!("{} – {}", v.fmt(piece.start), v.fmt(piece.end))) };
    painter.text(pos2(left, rect.top() + 26.0), Align2::LEFT_TOP, range, look::mono(11.0), if current { p.ink } else { p.muted });
    let x = ui.interact(x_rect, response.id.with("remove"), if idle { Sense::click() } else { Sense::hover() });
    let x_name = t!("join-row-remove-name", label = label.as_str());
    x.widget_info(|| WidgetInfo::labeled(Role::Button, idle, &x_name));
    look::element(ui, format!("join.row.{place}.remove"), &x_name, &x, idle);
    if x.hovered() && idle {
        ui.painter().rect_filled(x_rect, 4.0, p.hover);
    }
    look::icon(ui.painter(), Icon::Close, x_rect.center(), 14.0, if x.hovered() { p.ink } else { p.muted });
    look::focus_ring(ui, &x, x_rect, 4.0);
    look::focus_ring(ui, &response, rect.shrink(3.0), 4.0);
    let removed = x.on_hover_text(t!("join-row-remove-tip")).clicked();
    (rect, response, removed)
}

/// What a row of the join list offers on a right click, as Split Parts' rows do: only what applies
/// where the row is.
#[derive(Clone, Copy)]
pub(super) enum RowMenu {
    This,
    Before,
    After,
    All,
}

/// The right click menu of the row at `place` (from 1) of `count`: take this part out, the parts
/// before it (not on the first), after it (not on the last), or all of them (when there are more).
fn row_menu(ui: &mut egui::Ui, place: usize, count: usize) -> Option<RowMenu> {
    let mut chosen = None;
    let mut item = |ui: &mut egui::Ui, id: &str, text: String, what: RowMenu| {
        let r = ui.button(text.as_str());
        look::element(ui, format!("join.row.{place}.{id}"), &text, &r, true);
        if r.clicked() {
            chosen = Some(what);
            ui.close();
        }
    };
    item(ui, "remove", t!("join-menu-remove"), RowMenu::This);
    if place > 1 {
        item(ui, "remove_before", t!("join-menu-remove-before"), RowMenu::Before);
    }
    if place < count {
        item(ui, "remove_after", t!("join-menu-remove-after"), RowMenu::After);
    }
    if count > 1 {
        item(ui, "remove_all", t!("join-menu-remove-all"), RowMenu::All);
    }
    chosen
}

/// The gap a row dropped at `y` lands in: how many rows' middles are above it.
pub(super) fn rows_gap(rects: &[Rect], y: f32) -> usize {
    rects.iter().filter(|r| r.center().y < y).count()
}

/// A section heading in Join Parts.
pub(super) fn section(ui: &mut egui::Ui, p: &Palette, text: &str) {
    Frame::new().inner_margin(Margin { left: 16, right: 16, top: 12, bottom: 4 }).show(ui, |ui| {
        ui.label(RichText::new(text).font(look::semibold(12.0)).color(p.muted));
    });
}

/// A 24 px quiet button with a short label: the zoom controls.
pub(super) fn small_button(ui: &mut egui::Ui, p: &Palette, label: &str, name: &str, enabled: bool, id: &str) -> egui::Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), look::regular(12.0), p.ink);
    let (rect, response) = ui.allocate_exact_size(vec2((g.size().x + 16.0).max(24.0), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    look::element(ui, id, name, &response, enabled);
    if response.hovered() && enabled {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    ui.painter().galley(rect.center() - g.size() / 2.0, g, if enabled { p.ink } else { p.muted });
    look::focus_ring(ui, &response, rect, 6.0);
    response.on_hover_text(name)
}
