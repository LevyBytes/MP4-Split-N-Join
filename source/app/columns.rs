//! The main column, with the picture or the empty window's drop zone, and the right column:
//! Split Parts or Join Parts, an export's status, Save to, and the recent recordings.

use super::text::ago;
use super::*;

impl App {
    pub(super) fn main_column(&mut self, ui: &mut egui::Ui, p: &Palette) {
        pinching(ui); // every frame, so that a touch after a pinch starts clear
        if self.videos.is_empty() {
            self.empty(ui, p);
            return;
        }
        let bar = match self.mode {
            Mode::Split => {
                egui::Panel::bottom("timeline").exact_size(208.0).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(16, 12))).show(ui, |ui| self.split_timeline(ui, p));
                egui::Panel::bottom("transport").exact_size(56.0).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(16, 0))).show(ui, |ui| self.split_transport(ui, p)).response.rect
            }
            Mode::Join => {
                egui::Panel::bottom("join-timeline").exact_size(256.0).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(16, 12))).show(ui, |ui| self.join_timeline(ui, p));
                egui::Panel::bottom("join-transport").exact_size(56.0).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(16, 0))).show(ui, |ui| self.join_transport(ui, p)).response.rect
            }
        };
        let picture = self.picture(ui, p);
        // the mouse wheel over the picture or the bar under it, or a pinch there, moves the playhead
        let area = picture.union(bar);
        let notches = wheel_notches_at(ui, Id::unique("picture-wheel"), area, ui.rect_contains_pointer(area));
        if notches != 0 {
            self.scroll_playhead(notches);
        }
    }

    /// The picture, filling what the bars leave; returns where it is.
    pub(super) fn picture(&mut self, ui: &mut egui::Ui, p: &Palette) -> Rect {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, p.video);
        let (texture, aspect, tag) = match self.mode {
            Mode::Split => {
                let v = self.video();
                (v.and_then(|v| v.texture.clone()), v.map_or(16.0 / 9.0, |v| v.movie.aspect), None)
            }
            Mode::Join => {
                let shown = self.jview.shown.and_then(|(n, t)| self.index_of(n).map(|i| (i, t)));
                let piece = self.join.at(self.jpos).map(|(i, _)| self.join.pieces[i]);
                let tag = shown.zip(piece).map(|((i, t), piece)| (self.videos[i].number, piece.part, t!("picture-tag", time = self.videos[i].fmt(t), name = self.videos[i].name())));
                (self.jview.texture.clone().filter(|_| !self.join.is_empty()), shown.map_or(16.0 / 9.0, |(i, _)| self.videos[i].movie.aspect), tag)
            }
        };
        if let Some(tex) = &texture {
            let fit = fit(rect.shrink(12.0), aspect);
            painter.image(tex.id(), fit, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            let width = (fit.width() * ui.ctx().pixels_per_point()).round() as u32;
            for v in &self.videos {
                v.player.set_shown_width(width);
            }
        }
        if self.mode == Mode::Join && self.join.is_empty() {
            look::text(ui, rect.center(), Align2::CENTER_CENTER, t!("join-add-hint"), look::regular(13.0), Color32::from_gray(220));
        }
        if let Some((video, part, text)) = tag {
            let g = painter.layout_no_wrap(text, look::regular(12.0), Color32::from_rgb(0xf2, 0xf1, 0xec));
            let w = colours::label_width(&painter, video, Some(part), false);
            let back = Rect::from_min_size(rect.min + vec2(24.0, 24.0), vec2(8.0 + w + 8.0 + g.size().x + 8.0, 28.0));
            painter.rect_filled(back, 6.0, Color32::from_rgba_unmultiplied(11, 12, 14, 200));
            colours::label(&painter, pos2(back.left() + 8.0, back.center().y), video, Some(part), false, Color32::from_rgb(0xf2, 0xf1, 0xec));
            painter.galley(pos2(back.left() + 8.0 + w + 8.0, back.center().y - g.size().y / 2.0), g, Color32::from_rgb(0xf2, 0xf1, 0xec));
        }
        let name = if self.mode == Mode::Join { t!("picture-join-name") } else { t!("picture-name") };
        response.widget_info(|| WidgetInfo::labeled(Role::Video, true, &name));
        look::element(ui, "picture", name, &response, true);
        if response.clicked() && !pinching(ui) {
            self.press(Command::PlayToggle);
        }
        rect
    }

    pub(super) fn empty(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let area = ui.available_rect_before_wrap();
        ui.painter().rect_filled(area, 0.0, p.surface);
        let zone = Rect::from_center_size(area.center(), vec2(520.0_f32.min(area.width() - 64.0), 268.0));
        let corners = [zone.left_top(), zone.right_top(), zone.right_bottom(), zone.left_bottom(), zone.left_top()];
        ui.painter().extend(Shape::dashed_line(&corners, Stroke::new(2.0, p.control_line), 6.0, 4.0));
        look::icon(ui.painter(), Icon::Film, pos2(zone.center().x, zone.top() + 66.0), 44.0, p.muted);
        // nothing can be dropped on the window on Android, so there it asks to open one
        let (title, label) = if cfg!(target_os = "android") { (t!("open-title"), t!("toolbar-open")) } else { (t!("drop-title"), t!("drop-open")) };
        look::text(ui, pos2(zone.center().x, zone.top() + 120.0), Align2::CENTER_CENTER, title, look::semibold(20.0), p.ink);
        look::text(ui, pos2(zone.center().x, zone.top() + 152.0), Align2::CENTER_CENTER, t!("drop-formats"), look::regular(13.0), p.muted);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(pos2(zone.center().x, zone.top() + 204.0), vec2(zone.width(), 36.0))).layout(Layout::top_down(Align::Center)));
        let key = t!("key-ctrl-o");
        let mut button = Button::new(Kind::Primary, &label).id("empty.open").key(&key);
        button.strong_text = true;
        if button.show(&mut child).clicked() {
            self.open_dialog();
        }
    }

    // ---- right column -----------------------------------------------------------------------

    pub(super) fn pane(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.spacing_mut().item_spacing.y = 0.0;
        if self.videos.is_empty() {
            self.recent_pane(ui, p);
            return;
        }
        // Join Parts slides up over Split Parts (and back down), unless Windows animations are off
        let t = ui.ctx().animate_bool_with_time(Id::unique("join-slide"), self.mode == Mode::Join, if self.animations { 0.2 } else { 0.0 });
        let rect = ui.available_rect_before_wrap();
        if t <= 0.0 {
            self.split_pane(ui, p);
        } else if t >= 1.0 {
            self.join_pane(ui, p);
        } else {
            let mut under = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("split-under"));
            under.set_clip_rect(rect);
            self.split_pane(&mut under, p);
            let over = rect.translate(vec2(0.0, (1.0 - t) * rect.height()));
            let mut top = ui.new_child(egui::UiBuilder::new().max_rect(over).id_salt("join-over"));
            top.set_clip_rect(rect);
            top.painter().rect_filled(over, 0.0, p.surface);
            self.join_pane(&mut top, p);
            ui.ctx().request_repaint();
        }
    }

    /// The status of the last export of `kind`, with Show in folder and Play when it wrote files.
    pub(crate) fn status_box(&mut self, ui: &mut egui::Ui, p: &Palette, kind: JobKind) {
        let Some(status) = self.status.as_ref().filter(|s| s.kind() == kind) else { return };
        let line = self.status_line(status);
        let first = match status {
            Status::Done { files, .. } => files.first().cloned(),
            _ => None,
        };
        let failed = !matches!(status, Status::Done { .. });
        let mut open_folder = None;
        let mut play = None;
        ui.add_space(12.0);
        let r = Frame::new().fill(p.raised).stroke(Stroke::new(1.0, p.line_strong)).corner_radius(8).inner_margin(Margin { left: if failed { 16 } else { 12 }, right: 12, top: 8, bottom: 8 }).outer_margin(Margin::symmetric(16, 0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(line).font(look::regular(13.0)).color(p.ink));
            if let Some(first) = first {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    let label = t!("status-folder");
                    let folder = look::link(ui, &label, 13.0);
                    look::element(ui, "status.folder", label, &folder, true);
                    if folder.clicked() {
                        open_folder = Some(first.clone());
                    }
                    let play_label = if kind == JobKind::Join { t!("status-play-join") } else { t!("status-play-split") };
                    let play_link = look::link(ui, &play_label, 13.0);
                    look::element(ui, "status.play", play_label, &play_link, true);
                    if play_link.clicked() {
                        play = Some(first.clone());
                    }
                });
            }
        });
        r.response.widget_info(|| WidgetInfo::labeled(Role::Status, true, ""));
        if failed {
            let bar = Rect::from_min_size(r.response.rect.min, vec2(4.0, r.response.rect.height()));
            ui.painter().rect_filled(bar, CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }, p.attn);
        }
        if let Some(f) = open_folder {
            reveal(&f);
        }
        if let Some(f) = play {
            open_with_default(&f);
        }
    }

    /// Save to, its folder, and Change… to pick another; `extra` draws under it.
    pub(crate) fn save_to(&mut self, ui: &mut egui::Ui, p: &Palette, id: &str, folder: Option<PathBuf>, extra: impl FnOnce(&mut egui::Ui)) {
        let mut change = false;
        egui::Panel::bottom(id.to_owned()).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin { left: 16, right: 16, top: 8, bottom: 12 })).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("save-to")).font(look::regular(12.0)).color(p.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let r = look::link(ui, &t!("save-change"), 12.0).on_hover_text(t!("save-change-tip"));
                    look::element(ui, "save_to.change", t!("save-change-name"), &r, true);
                    if r.clicked() {
                        change = true;
                    }
                });
            });
            if let Some(folder) = &folder {
                let whole = crate::files::shown(folder);
                let cut = whole.rfind(['\\', '/']).map_or(0, |i| i + 1);
                let shown = look::fit_middle(ui, &whole[..cut], &whole[cut..], &look::regular(12.0), ui.available_width());
                ui.label(RichText::new(shown).font(look::regular(12.0)).color(p.ink)).on_hover_text(&whole);
            }
            extra(ui);
        });
        if change {
            self.pick(Pick::SaveFolder, "", folder);
        }
    }

    pub(super) fn recent_pane(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let folder = self.settings.last_dir.as_deref().map(crate::files::shown).unwrap_or_default();
        pane_head(ui, p, &t!("recent-title"), "", &folder);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let mut chosen = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if self.settings.recent.is_empty() {
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.label(RichText::new(t!("recent-empty")).font(look::regular(13.0)).color(p.muted));
                });
            }
            for (k, r) in self.settings.recent.iter().enumerate() {
                let missing = !crate::files::exists(&r.path);
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), if missing { Sense::hover() } else { Sense::click() });
                let name = r.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let open = t!("recent-open", name = name.as_str());
                response.widget_info(|| WidgetInfo::labeled(Role::Button, !missing, &open));
                look::element(ui, format!("recent.{}", k + 1), open, &response, !missing);
                if response.hovered() && !missing {
                    ui.painter().rect_filled(rect, 0.0, p.hover);
                }
                ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.line));
                let shown = look::fit_middle(ui, &name, "", &look::semibold(13.0), rect.width() - 32.0);
                ui.painter().text(pos2(rect.left() + 16.0, rect.top() + 8.0), Align2::LEFT_TOP, shown, look::semibold(13.0), if missing { p.muted } else { p.ink });
                let length = timefmt::format(Tick::from_rational(r.duration_ms, 1, 1000), r.duration_ms >= 3_600_000);
                let facts = if missing {
                    t!("recent-missing")
                } else if r.opened == 0 {
                    format!("{length} · {}", size_text(r.bytes))
                } else {
                    t!("recent-opened", length = length, size = size_text(r.bytes), ago = ago(now.saturating_sub(r.opened)))
                };
                ui.painter().text(pos2(rect.left() + 16.0, rect.top() + 28.0), Align2::LEFT_TOP, facts, look::regular(12.0), p.muted);
                look::focus_ring(ui, &response, rect.shrink(4.0), 4.0);
                if response.clicked() {
                    chosen = Some(r.path.clone());
                }
            }
        });
        if let Some(path) = chosen {
            self.open(&path);
        }
    }
}

pub(crate) fn pane_head(ui: &mut egui::Ui, p: &Palette, title: &str, count: &str, summary: &str) {
    let r = Frame::new().inner_margin(Margin { left: 16, right: 16, top: 12, bottom: 12 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).font(look::semibold(14.0)).color(p.ink));
            // no count, no label: an empty one would be a stop for screen readers with nothing to read
            if !count.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(count).font(look::regular(12.0)).color(p.muted));
                });
            }
        });
        if !summary.is_empty() {
            ui.add(egui::Label::new(RichText::new(summary).font(look::regular(12.0)).color(p.muted)).truncate());
        }
    });
    let rect = r.response.rect;
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.line));
}

pub(crate) fn diamond(painter: &egui::Painter, c: egui::Pos2, r: f32, color: Color32) {
    painter.add(Shape::convex_polygon(vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)], color, Stroke::NONE));
}

/// Show the file selected in Explorer.
pub(super) fn reveal(file: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", file.display())).spawn();
    #[cfg(not(windows))]
    if let Some(dir) = file.parent() {
        open_with_default(dir);
    }
}

pub(super) fn open_with_default(path: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "android")]
    crate::android::show_folder(path);
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

/// The largest rectangle of aspect `aspect` centred in `r`.
pub(super) fn fit(r: Rect, aspect: f32) -> Rect {
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    let size = if r.width() / r.height().max(1.0) > aspect { vec2(r.height() * aspect, r.height()) } else { vec2(r.width(), r.width() / aspect) };
    Rect::from_center_size(r.center(), size)
}
