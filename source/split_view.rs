//! Split mode: the transport and timeline under the picture, and Split Parts on the right, whose
//! header picks the video to split and whose foot is the Join Parts bar.
//!
//! `split_view/timeline.rs`: the timeline.

use egui::epaint::{CornerRadius, Shadow};
use egui::text::LayoutJob;
use egui::{Align, Align2, Color32, Frame, Id, Layout, Margin, Rect, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextFormat, WidgetInfo, pos2, vec2};
use filmcraft_time::Tick;

use crate::app::{App, JobKind, Mode, clock, detail_start, diamond, grouped, pinching, size_text, span_length, span_narrower, span_text, span_wider, wheel_notches};
use crate::colours;
use crate::commands::{At, Command};
use crate::look::{self, Button, Icon, Kind, Palette};
use crate::video::{Row, Video};
use crate::{language, t, timefmt};

mod timeline;

pub(crate) use timeline::{detail_head, keyframes, mark, ruler};

impl App {
    /// The buttons that move the playhead, in either mode: to the split point (seam) before, a
    /// frame back, play, a frame on, to the split point (seam) after, and a second either way.
    /// `steps` names the frame buttons and their tips, `jumps` the jump buttons and theirs.
    pub(crate) fn transport_buttons(&mut self, ui: &mut egui::Ui, tight: bool, steps: (&str, &str, &str, &str), jumps: (&str, &str, &str, &str)) {
        let ((back, back_tip, forward, forward_tip), (prev, prev_tip, next, next_tip)) = (steps, jumps);
        if Button::new(Kind::Secondary, "").id("play.previous").icon(Icon::PrevSplit).name(prev).show(ui).on_hover_text(prev_tip).clicked() {
            self.press(Command::PlayJump { forward: false });
        }
        if Button::new(Kind::Secondary, "").id("play.back").icon(Icon::Prev).name(back).show(ui).on_hover_text(back_tip).clicked() {
            self.press(Command::PlayStep { frames: -1, seconds: 0 });
        }
        let (icon, name) = if self.playing.is_some() || self.jplaying.is_some() { (Icon::Pause, t!("play-pause")) } else { (Icon::Play, t!("play-play")) };
        if Button::new(Kind::Round, "").id("play.toggle").icon(icon).name(&name).show(ui).on_hover_text(&name).clicked() {
            self.press(Command::PlayToggle);
        }
        if Button::new(Kind::Secondary, "").id("play.forward").icon(Icon::Next).name(forward).show(ui).on_hover_text(forward_tip).clicked() {
            self.press(Command::PlayStep { frames: 1, seconds: 0 });
        }
        if Button::new(Kind::Secondary, "").id("play.next").icon(Icon::NextSplit).name(next).show(ui).on_hover_text(next_tip).clicked() {
            self.press(Command::PlayJump { forward: true });
        }
        if !tight {
            ui.add_space(4.0);
            if Button::new(Kind::Quiet, &t!("second-back")).id("play.back_second").name(&t!("second-back-name")).show(ui).on_hover_text(t!("key-shift-left")).clicked() {
                self.press(Command::PlayStep { frames: 0, seconds: -1 });
            }
            if Button::new(Kind::Quiet, &t!("second-forward")).id("play.forward_second").name(&t!("second-forward-name")).show(ui).on_hover_text(t!("key-shift-right")).clicked() {
                self.press(Command::PlayStep { frames: 0, seconds: 1 });
            }
        }
    }

    pub(crate) fn split_transport(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let idle = self.job.is_none();
        let Some(v) = self.video() else { return };
        let hours = v.hours;
        let total = v.fmt(v.duration());
        let frame = v.movie.timeline.frame_index(v.pos).map_or(0, |i| i + 1);
        let pos_text = v.fmt(v.pos);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // narrow windows drop the length and frame number, then the one second buttons and the
            // S on Split here (the keys still work, and the names and tips still say them)
            let roomy = ui.available_width() >= 860.0;
            let tight = ui.available_width() < 660.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let cuts = [t!("cut-exact"), t!("cut-keyframe")];
                if let Some(i) = look::segmented(ui, Id::unique("cut_at"), &[&cuts[0], &cuts[1]], usize::from(self.settings.key_frames_only), &["cut.exact", "cut.keyframe"]) {
                    self.press(Command::Cut { keyframes: i == 1 });
                }
                if roomy {
                    ui.label(RichText::new(t!("cut-at")).font(look::regular(12.0)).color(p.muted));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // Split here at the far left, by the buttons that find the frame to split at
                    let (label, name) = (t!("split-here"), t!("split-here-name"));
                    let mut split = Button::new(Kind::Strong, &label).id("split.here").icon(Icon::Cut).name(&name).enabled(idle);
                    if !tight {
                        split = split.key("S");
                    }
                    if split.show(ui).on_hover_text(t!("split-here-tip")).clicked() {
                        self.press(Command::SplitHere { video: None, at: None });
                    }
                    ui.add_space(8.0);
                    let (back, forward) = if self.settings.key_frames_only { (t!("step-back-keyframe"), t!("step-forward-keyframe")) } else { (t!("step-back"), t!("step-forward")) };
                    let jumps = [t!("jump-split-back"), t!("jump-split-back-tip"), t!("jump-split-next"), t!("jump-split-next-tip")];
                    self.transport_buttons(ui, tight, (&back, &back, &forward, &forward), (&jumps[0], &jumps[1], &jumps[2], &jumps[3]));
                    ui.add_space(8.0);
                    let width = if hours { 128.0 } else { 112.0 };
                    let edit = egui::TextEdit::singleline(&mut self.time_text).font(look::mono(16.0)).desired_width(width - 16.0).min_size(vec2(width, 32.0)).margin(Margin::symmetric(8, 6)).align(Align2::LEFT_CENTER);
                    let r = ui.add(edit).on_hover_text(t!("time-tip"));
                    let name = t!("time-name");
                    look::time_field(ui, &r, &name);
                    look::element(ui, "time", name, &r, true);
                    if r.lost_focus() {
                        match timefmt::parse(&self.time_text) {
                            Some(t) => self.press(Command::PlaySeek { at: At::Time(t) }),
                            None => self.time_text = pos_text,
                        }
                    }
                    if roomy {
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(RichText::new(t!("time-of", total = total.as_str())).font(look::regular(12.0)).color(p.muted));
                            ui.label(RichText::new(t!("time-frame", frame = grouped(frame))).font(look::regular(12.0)).color(p.muted));
                        });
                    }
                });
            });
        });
    }

    // ---- Split Parts ------------------------------------------------------------------------

    pub(crate) fn split_pane(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(v) = self.video() else { return };
        let rows = v.rows();
        let kept: Vec<&Row> = rows.iter().filter(|r| r.kept).collect();
        let kept_secs: f64 = kept.iter().map(|r| (r.end - r.start).seconds()).sum();
        let total_secs = v.duration().seconds().max(1e-9);
        let count = if rows.is_empty() { String::new() } else { t!("split-count", parts = rows.len(), points = v.points.len()) };
        let summary = if rows.is_empty() { t!("split-none") } else { t!("split-keeping", kept = kept.len(), length = v.fmt(Tick::from_seconds_f64(kept_secs)), size = size_text((v.bytes as f64 * kept_secs / total_secs) as u64)) };
        self.split_header(ui, p, &count, &summary);
        self.status_box(ui, p, JobKind::Split);

        // the Join Parts bar at the very bottom, and where the files go above it
        self.join_bar(ui, p);
        let Some(v) = self.video() else { return };
        let folder = self.output_folder(Some(v));
        let planned = folder.as_ref().map(|f| v.planned(&rows, f)).unwrap_or_default();
        let existing: Vec<String> = if self.job.is_none() { planned.iter().flatten().filter(|f| crate::files::exists(f)).filter_map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned())).collect() } else { Vec::new() };
        let p2 = *p;
        self.save_to(ui, p, "pane_foot", folder, move |ui| {
            if !existing.is_empty() {
                exists_notice(ui, &p2, &existing);
            }
        });

        // the parts
        let number = self.video().map_or(0, |v| v.number);
        let writing = self.job.as_ref().filter(|j| j.kind == JobKind::Split && j.video == Some(number)).map(|j| {
            let now = j.progress.current.lock().map(|c| c.clone()).unwrap_or_default();
            (j.files.iter().position(|f| *f == now).unwrap_or(0), (j.progress.fraction() * 100.0).round() as u32)
        });
        let Some(v) = self.videos.get_mut(self.active) else { return };
        let current = v.current_part(&rows);
        let scroll_to = current.filter(|&c| v.scrolled_to != Some(c));
        v.scrolled_to = current;
        let v = &self.videos[self.active];
        let (stem, ext) = v.stem_and_ext();
        let mut actions = Vec::new();
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        egui::ScrollArea::vertical().auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if rows.is_empty() {
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.label(RichText::new(t!("split-help")).font(look::regular(13.0)).color(p.muted));
                });
                return;
            }
            let mut file_no = 0;
            for (i, row) in rows.iter().enumerate() {
                if row.kept {
                    file_no += 1;
                }
                let state = writing.map(|(index, percent)| {
                    if !row.kept {
                        (t!("part-skipped"), false)
                    } else if file_no - 1 < index {
                        (t!("part-written"), false)
                    } else if file_no - 1 == index {
                        (t!("part-writing", percent = percent), true)
                    } else {
                        (t!("part-waiting"), false)
                    }
                });
                let suffix = format!("-{file_no:02}.{ext}");
                actions.extend(part_row(ui, p, v, i, rows.len(), row, current == Some(i), scroll_to == Some(i), (&stem, &suffix), state));
            }
        });
        for a in actions {
            self.press(a);
        }
    }

    /// Split Parts, the video being split and its facts: a button that lists the open videos to
    /// choose another, as the tabs do.
    fn split_header(&mut self, ui: &mut egui::Ui, p: &Palette, count: &str, summary: &str) {
        let Some(v) = self.video() else { return };
        let number = v.number;
        let (stem, ext) = v.stem_and_ext();
        let facts = v.facts();
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 104.0), Sense::click());
        let name = t!("split-chooser-name", number = number);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        look::element(ui, "split.chooser", &name, &response, true);
        let painter = ui.painter_at(rect);
        if response.hovered() {
            painter.rect_filled(rect, 0.0, p.tint);
        }
        painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.line));
        let (left, right) = (rect.left() + 16.0, rect.right() - 16.0);
        painter.text(pos2(left, rect.top() + 22.0), Align2::LEFT_CENTER, t!("split-title"), look::semibold(14.0), p.ink);
        painter.text(pos2(right, rect.top() + 22.0), Align2::RIGHT_CENTER, count, look::regular(12.0), p.muted);
        let which = rect.top() + 46.0;
        let chip = colours::label(&painter, pos2(left, which), number, None, false, p.ink);
        look::icon(&painter, Icon::Down, pos2(right - 8.0, which), 16.0, p.muted);
        let name_left = chip.right() + 8.0;
        let shown = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::regular(12.0), (right - 24.0 - name_left).max(8.0));
        painter.text(pos2(name_left, which), Align2::LEFT_CENTER, shown, look::regular(12.0), p.ink);
        let facts = look::fit_middle(ui, &facts, "", &look::regular(12.0), right - left);
        painter.text(pos2(left, rect.top() + 60.0), Align2::LEFT_TOP, facts, look::regular(12.0), p.muted);
        let summary = look::fit_middle(ui, summary, "", &look::regular(12.0), right - left);
        painter.text(pos2(left, rect.top() + 76.0), Align2::LEFT_TOP, summary, look::regular(12.0), p.muted);
        look::focus_ring(ui, &response, rect.shrink(3.0), 4.0);
        let mut chosen = None;
        egui::Popup::menu(&response).width(rect.width() - 24.0).show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, v) in self.videos.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                let on = i == self.active;
                let rows = v.rows();
                let info = if rows.is_empty() { t!("chooser-none") } else { t!("chooser-parts", parts = rows.len(), kept = rows.iter().filter(|r| r.kept).count()) };
                let label = format!("V{} {}", v.number, v.name());
                resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, on, &label));
                look::element(ui, format!("split.chooser.V{}", v.number), &label, &resp, true);
                let painter = ui.painter();
                if on {
                    painter.rect_filled(r, 4.0, p.selected);
                    painter.rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 }, p.accent);
                } else if resp.hovered() {
                    painter.rect_filled(r, 4.0, p.hover);
                }
                let chip = colours::label(painter, pos2(r.left() + 8.0, r.center().y), v.number, None, false, p.ink);
                let text_left = chip.right() + 8.0;
                let width = r.right() - 8.0 - text_left;
                let (stem, ext) = v.stem_and_ext();
                let name = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::semibold(12.0), width);
                painter.text(pos2(text_left, r.top() + 4.0), Align2::LEFT_TOP, name, look::semibold(12.0), p.ink);
                let facts = format!("{} · {info}", t!("video-short", height = v.movie.height, rate = v.fps_text(), length = clock(v.duration())));
                let facts = look::fit_middle(ui, &facts, "", &look::regular(11.0), width);
                painter.text(pos2(text_left, r.top() + 21.0), Align2::LEFT_TOP, facts, look::regular(11.0), p.muted);
                look::focus_ring(ui, &resp, r.shrink(2.0), 4.0);
                if resp.clicked() {
                    chosen = Some(i);
                    ui.close();
                }
            }
        });
        if let Some(i) = chosen {
            self.press(Command::VideoSelect { video: self.videos[i].number });
        }
    }

    /// `5 parts from 2 videos`.
    pub(crate) fn join_count(&self) -> String {
        t!("join-count", parts = self.join.len(), videos = self.join.videos())
    }

    /// The Join Parts bar at the foot of Split Parts: what the join holds; a click opens Join mode.
    fn join_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let sub = if self.join.is_empty() {
            t!("join-bar-empty")
        } else {
            let total = self.join.total();
            format!("{} · {}", self.join_count(), timefmt::format(total, timefmt::shows_hours(total)))
        };
        let clip = ui.clip_rect();
        let mut open = false;
        egui::Panel::bottom("join-bar").exact_size(56.0).resizable(false).frame(Frame::new().fill(p.raised)).show(ui, |ui| {
            let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click());
            let name = t!("join-bar-name");
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            look::element(ui, "mode.join", name, &response, true);
            let shadow = Shadow { offset: [0, -4], blur: 12, spread: 0, color: Color32::from_black_alpha(31) };
            ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(clip).add(shadow.as_shape(rect, 0));
            let painter = ui.painter();
            painter.rect_filled(rect, 0.0, if response.hovered() { p.tint } else { p.raised });
            painter.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, p.control_line));
            let left = rect.left() + 16.0;
            painter.text(pos2(left, rect.top() + 8.0), Align2::LEFT_TOP, t!("join-title"), look::semibold(14.0), p.ink);
            let sub = look::fit_middle(ui, &sub, "", &look::regular(12.0), rect.width() - 64.0);
            painter.text(pos2(left, rect.top() + 30.0), Align2::LEFT_TOP, sub, look::regular(12.0), p.muted);
            look::icon(painter, Icon::Up, pos2(rect.right() - 24.0, rect.center().y), 16.0, p.muted);
            look::focus_ring(ui, &response, rect.shrink(3.0), 4.0);
            if response.on_hover_text("J").clicked() {
                open = true;
            }
        });
        if open {
            self.press(Command::Mode(Mode::Join));
        }
    }
}

/// Files that Export would replace: named, with the note that it asks first.
pub(crate) fn exists_notice(ui: &mut egui::Ui, p: &Palette, existing: &[String]) {
    let n = existing.len();
    let lead = t!("exists-lead", count = n);
    let names = if n <= 2 { language::list(existing) } else { t!("exists-more", first = existing[0].as_str(), second = existing[1].as_str(), more = n - 2) };
    ui.add_space(4.0);
    let r = Frame::new().fill(p.attn_soft).stroke(Stroke::new(1.0, p.attn_line)).corner_radius(6).inner_margin(Margin { left: 12, right: 8, top: 8, bottom: 8 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut job = LayoutJob::default();
        job.append(&lead, 0.0, TextFormat { font_id: look::semibold(12.0), color: p.ink, ..Default::default() });
        job.append(&format!(" {}", t!("full-stop", text = names, next = t!("exists-ask", count = n))), 0.0, TextFormat { font_id: look::regular(12.0), color: p.ink, ..Default::default() });
        job.wrap.max_width = ui.available_width();
        ui.label(job);
    });
    let bar = Rect::from_min_size(r.response.rect.min, vec2(4.0, r.response.rect.height()));
    ui.painter().rect_filled(bar, CornerRadius { nw: 6, sw: 6, ne: 0, se: 0 }, p.attn);
}

#[allow(clippy::too_many_arguments)]
fn part_row(ui: &mut egui::Ui, p: &Palette, v: &Video, i: usize, count: usize, row: &Row, current: bool, scroll: bool, file: (&str, &str), state: Option<(String, bool)>) -> Vec<Command> {
    let mut actions = Vec::new();
    let n = i + 1;
    let height = if row.kept { 64.0 } else { 48.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let row_name = t!("part-name", n = n, span = t!("time-span", from = v.fmt(row.start), to = v.fmt(row.end)));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &row_name));
    look::element(ui, format!("parts.P{n}"), row_name, &response, true);
    if scroll {
        response.scroll_to_me(Some(Align::Center));
    }
    let painter = ui.painter();
    if current {
        painter.rect_filled(rect, 0.0, p.selected);
        painter.rect_filled(Rect::from_min_size(rect.min, vec2(4.0, rect.height())), 0.0, p.accent);
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, p.hover);
    }
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.line));
    let left = rect.left() + 16.0;
    let right = rect.right() - 16.0 - 72.0 - 12.0;
    let strong = if row.kept { p.ink } else { p.muted };
    let quiet = if current { p.ink } else { p.muted };
    colours::tag(painter, pos2(left, rect.top() + 16.0), &t!("part-tag", n = n), colours::part_look(n, row.kept, p), false);
    painter.text(pos2(right, rect.top() + 9.0), Align2::RIGHT_TOP, v.fmt(row.end - row.start), look::mono(12.0), strong);
    painter.text(pos2(left, rect.top() + 27.0), Align2::LEFT_TOP, format!("{} – {}", v.fmt(row.start), v.fmt(row.end)), look::mono(11.0), quiet);
    if row.kept {
        let name = look::fit_middle(ui, file.0, file.1, &look::regular(11.0), right - left);
        painter.text(pos2(left, rect.top() + 44.0), Align2::LEFT_TOP, name, look::regular(11.0), quiet);
    }
    match state {
        Some((text, now)) => {
            look::text(ui, pos2(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, text, if now { look::semibold(12.0) } else { look::regular(12.0) }, if row.kept { p.ink } else { p.muted });
        }
        None => {
            let pill = Rect::from_center_size(pos2(rect.right() - 16.0 - 36.0, rect.center().y), vec2(72.0, 28.0));
            let name = t!("part-keep-name", n = n);
            let pill = look::keep_toggle(ui, pill, ui.scope_id().with(("keep", i)), row.kept, &name);
            look::element(ui, format!("parts.P{n}.keep"), &name, &pill, true);
            if pill.clicked() {
                actions.push(Command::SplitKeep { video: None, part: Some(n), keep: !row.kept });
            }
        }
    }
    response.context_menu(|ui| {
        // split points from 1: the one after part n is point n
        let mut item = |ui: &mut egui::Ui, id: &str, text: &str, point: Option<usize>| {
            let r = ui.button(text);
            look::element(ui, id, text, &r, true);
            if r.clicked() {
                actions.push(Command::SplitRemove { video: None, point });
                ui.close();
            }
        };
        if i + 1 < count {
            item(ui, "parts.remove_after", &t!("parts-remove-after"), Some(n));
        }
        if i > 0 {
            item(ui, "parts.remove_before", &t!("parts-remove-before"), Some(i));
        }
        item(ui, "parts.remove_all", &t!("parts-remove-all"), None);
    });
    if response.clicked() {
        actions.push(Command::PlaySeek { at: At::Time(row.start) });
    }
    actions
}
