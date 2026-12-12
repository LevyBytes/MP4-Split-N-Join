//! Join mode's transport, and its timeline under the picture: a block for each part, zoomed and
//! scrolled with the mouse wheel, and the detail strip around the playhead.

use super::pane::small_button;
use super::*;

impl App {
    pub(crate) fn join_transport(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let idle = self.job.is_none();
        let hours = self.jhours();
        let selected = self.selected().map(|i| (i, self.join.pieces[i]));
        let label = selected.map_or_else(String::new, |(_, s)| colours::name(s.video, s.part));
        let last = self.join.len().saturating_sub(1);
        let total = self.jfmt(self.join.total());
        let frame = self.joined_frame();
        let pos_text = self.jfmt(self.jpos);
        let (earlier, later, remove) = (t!("join-earlier-name", label = label.as_str()), t!("join-later-name", label = label.as_str()), t!("join-remove-name", label = label.as_str()));
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // narrow windows drop Selected, the length and frame number, then the one second
            // buttons and the key on Remove, as Split's controls do
            let roomy = ui.available_width() >= 860.0;
            let tight = ui.available_width() < 660.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let can_later = idle && selected.is_some_and(|(i, _)| i < last);
                if Button::new(Kind::Secondary, "").id("join.later").icon(Icon::Right).name(&later).enabled(can_later).show(ui).on_hover_text(t!("join-later-tip")).clicked() {
                    self.move_selected(true);
                }
                let can_earlier = idle && selected.is_some_and(|(i, _)| i > 0);
                if Button::new(Kind::Secondary, "").id("join.earlier").icon(Icon::Left).name(&earlier).enabled(can_earlier).show(ui).on_hover_text(t!("join-earlier-tip")).clicked() {
                    self.move_selected(false);
                }
                ui.spacing_mut().item_spacing.x = 8.0;
                if roomy && let Some((_, s)) = selected {
                    let w = colours::label_width(ui.painter(), s.video, Some(s.part), false);
                    let (r, _) = ui.allocate_exact_size(vec2(w + 2.0, 24.0), Sense::hover());
                    colours::label(ui.painter(), pos2(r.left() + 1.0, r.center().y), s.video, Some(s.part), false, p.ink);
                    ui.label(RichText::new(t!("join-selected")).font(look::regular(12.0)).color(p.muted));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // Remove at the far left, by the buttons that find the part to take out
                    let (label, key) = (t!("join-remove"), t!("key-del"));
                    let mut b = Button::new(Kind::Secondary, &label).id("join.remove").name(&remove).enabled(idle && selected.is_some());
                    if !tight {
                        b = b.key(&key);
                    }
                    if b.show(ui).on_hover_text(t!("join-remove-tip")).clicked() {
                        self.press(Command::JoinRemove { place: None });
                    }
                    ui.add_space(8.0);
                    let steps = [t!("step-back-seams"), t!("step-back"), t!("step-forward")];
                    let jumps = [t!("jump-seam-back"), t!("jump-seam-back-tip"), t!("jump-seam-next"), t!("jump-seam-next-tip")];
                    self.transport_buttons(ui, tight, (&steps[0], &steps[1], &steps[2], &steps[2]), (&jumps[0], &jumps[1], &jumps[2], &jumps[3]));
                    ui.add_space(8.0);
                    let width = if hours { 128.0 } else { 112.0 };
                    let edit = egui::TextEdit::singleline(&mut self.time_text).font(look::mono(16.0)).desired_width(width - 16.0).min_size(vec2(width, 32.0)).margin(Margin::symmetric(8, 6)).align(Align2::LEFT_CENTER);
                    let r = ui.add(edit).on_hover_text(t!("time-join-tip"));
                    let name = t!("time-join-name");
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

    // ---- timeline ---------------------------------------------------------------------------

    pub(crate) fn join_timeline(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let pieces = self.join.pieces.clone();
        let n = pieces.len();
        let total = self.join.total();
        let starts: Vec<Tick> = (0..n).map(|i| self.join.start_of(i)).collect();
        let lens: Vec<f64> = (0..n).map(|i| self.join.shown(i).seconds()).collect();
        let bad: Vec<bool> = self.join_mismatches().iter().map(Option::is_some).collect();
        let at = self.join.at(self.jpos);
        let jpos = self.jpos;
        let fmt = |t: Tick| timefmt::format(t, timefmt::shows_hours(total));
        ui.spacing_mut().item_spacing.y = 8.0;
        let width = ui.available_width();

        // heading: what the join is, and the zoom, or what is held
        let (head, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
        let what = if n == 0 { t!("join-what-empty") } else { t!("join-what", count = n, length = fmt(total)) };
        let what = look::text(ui, head.left_center(), Align2::LEFT_CENTER, what, look::regular(12.0), p.muted);
        let mut zoom_by = None;
        if let Some(d) = &self.jview.drag {
            let held = pieces[d.from];
            // after the held part's label
            let g = ui.painter().layout_no_wrap(format!(" {}", t!("join-held")), look::regular(12.0), p.muted);
            let w = colours::label_width(ui.painter(), held.video, Some(held.part), false);
            let x = head.right() - g.size().x - w;
            if x > what.right() + 16.0 {
                colours::label(ui.painter(), pos2(x, head.center().y), held.video, Some(held.part), false, p.ink);
                ui.painter().galley(pos2(x + w, head.center().y - g.size().y / 2.0), g, p.muted);
            }
        } else if n > 0 {
            let mut tools = ui.new_child(egui::UiBuilder::new().max_rect(head).layout(Layout::right_to_left(Align::Center)));
            tools.spacing_mut().item_spacing.x = 4.0;
            if small_button(&mut tools, p, "+", &t!("zoom-in-tip"), self.jview.zoom < MAX_ZOOM, "zoom.in").clicked() {
                zoom_by = Some(ZOOM_STEP);
            }
            if small_button(&mut tools, p, &t!("zoom-fit"), &t!("zoom-fit-tip"), true, "zoom.fit").clicked() {
                self.jview.zoom = 1.0;
                self.jview.scroll = 0.0;
            }
            if small_button(&mut tools, p, "−", &t!("zoom-out-tip"), self.jview.zoom > 1.0, "zoom.out").clicked() {
                zoom_by = Some(1.0 / ZOOM_STEP);
            }
            let hint = t!("zoom-hint");
            let g = tools.painter().layout_no_wrap(hint.clone(), look::regular(12.0), p.muted);
            if g.size().x + 8.0 < tools.available_width() - what.width() - 16.0 {
                tools.add_space(4.0);
                tools.label(RichText::new(hint).font(look::regular(12.0)).color(p.muted));
            }
        }

        // the blocks
        // a fixed id: the heading above changes while a part is held, which would change an
        // automatic one, and egui would lose the drag before the part is dropped
        let (view, _) = ui.allocate_exact_size(vec2(width, 80.0), Sense::hover());
        let response = ui.interact(view, egui::Id::unique("join-timeline"), Sense::click_and_drag());
        let vw = view.width();
        let pinch = pinching(ui);
        // a pinch drops a held part where it was, as it is not a drag
        if pinch {
            self.jview.drag = None;
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let pinched = ui.input(|i| i.multi_touch().map(|t| t.center_pos).filter(|c| view.contains(*c)));
        let holding = self.jview.drag.is_some();
        if let Some(f) = zoom_by {
            zoom_view(&mut self.jview, f, vw / 2.0, &lens, vw);
        }
        // the mouse wheel zooms (a notch a zoom button's step, about the pointer), and scrolls while
        // a part is held, so it can be carried past the edge; sideways scrolling always scrolls; a
        // pinch over the blocks zooms about its centre
        if n > 0 && (response.hovered() || holding || pinched.is_some()) {
            let (wheel, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
            let anchor = pinched.or(pointer).map_or(vw / 2.0, |q| (q.x - view.left()).clamp(0.0, vw));
            if zoom != 1.0 {
                zoom_view(&mut self.jview, zoom.clamp(1.0 / ZOOM_STEP, ZOOM_STEP), anchor, &lens, vw);
            } else if holding {
                self.jview.scroll -= if wheel.x.abs() > wheel.y.abs() { wheel.x } else { wheel.y };
            } else {
                if wheel.y != 0.0 {
                    zoom_view(&mut self.jview, ZOOM_STEP.powf(wheel.y / NOTCH), anchor, &lens, vw);
                }
                self.jview.scroll -= wheel.x;
            }
        }
        let (xs, ws, track) = layout(&lens, vw, self.jview.zoom);
        let max_scroll = (track - vw).max(0.0);
        // carried near an edge: the timeline scrolls on its own
        if holding
            && response.dragged()
            && let Some(q) = pointer
        {
            if q.x < view.left() + 32.0 {
                self.jview.scroll -= 8.0;
            } else if q.x > view.right() - 32.0 {
                self.jview.scroll += 8.0;
            }
            ui.ctx().request_repaint();
        }
        // playing: the playhead stays in view
        let play_x = at.map(|(i, off)| xs[i] + (off.seconds() / lens[i].max(1e-9)) as f32 * ws[i]);
        if self.jplaying.is_some()
            && !holding
            && let Some(x) = play_x
            && (x < self.jview.scroll || x > self.jview.scroll + vw)
        {
            self.jview.scroll = x - vw * 0.1;
        }
        self.jview.scroll = self.jview.scroll.clamp(0.0, max_scroll);
        let scroll = self.jview.scroll;
        let bx = |i: usize| view.left() + xs[i] - scroll;
        let hit = |x: f32| (0..n).find(|&i| x >= bx(i) && x < bx(i) + ws[i]);
        let gap_at = |x: f32| (0..n).filter(|&j| bx(j) + ws[j] / 2.0 < x).count();
        // for screen readers: the time and frame in the joined video, and a frame each way
        let value = t!("timeline-value", time = fmt(jpos), frame = grouped(self.joined_frame()));
        let step = at.map_or(0.0, |(i, _)| pieces[i].frame.seconds());
        let mut asked = look::timeline(ui, &response, &t!("join-timeline-name"), jpos.seconds(), total.seconds(), step, &value);
        look::heard_when_moved(ui, &response, self.jplaying.is_none());
        look::element(ui, "join.timeline", t!("join-timeline"), &response, true);
        for (i, piece) in pieces.iter().enumerate() {
            look::element_rect(ui, format!("join.block.{}", i + 1), colours::name(piece.video, piece.part), Rect::from_min_size(pos2(bx(i), view.top()), vec2(ws[i], view.height())).intersect(view), self.job.is_none());
        }

        let mut seek = None;
        let mut moved = None;
        if response.drag_started()
            && self.job.is_none()
            && !pinch
            && let Some(q) = response.interact_pointer_pos()
            && let Some(i) = hit(q.x)
        {
            self.pause();
            self.jview.drag = Some(Drag { from: i, grab: q.x - bx(i) });
        }
        let drop = self.jview.drag.as_ref().zip(ui.input(|i| i.pointer.interact_pos())).map(|(d, q)| (d.from, d.grab, gap_at(q.x), q.x));
        if response.drag_stopped()
            && self.jview.drag.take().is_some()
            && let Some((from, _, gap, _)) = drop
        {
            moved = Some((from, gap));
        }
        if response.clicked()
            && !pinch
            && let Some(q) = response.interact_pointer_pos()
            && let Some(i) = hit(q.x)
        {
            let f = f64::from(((q.x - bx(i)) / ws[i]).clamp(0.0, 1.0));
            seek = Some(starts[i] + Tick::from_seconds_f64(lens[i] * f));
        }
        if self.jview.drag.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if response.hovered() && pointer.and_then(|q| hit(q.x)).is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }

        let painter = ui.painter_at(view);
        if n == 0 {
            let r = view.shrink2(vec2(0.0, 4.0));
            let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            painter.extend(Shape::dashed_line(&corners, Stroke::new(2.0, p.control_line), 6.0, 4.0));
            painter.text(r.center(), Align2::CENTER_CENTER, t!("join-add-hint"), look::regular(12.0), p.muted);
        }
        let lifted = drop.map(|(from, ..)| from);
        for (i, piece) in pieces.iter().enumerate() {
            let x = bx(i);
            if x > view.right() || x + ws[i] < view.left() {
                continue;
            }
            let r = Rect::from_min_size(pos2(x, view.top() + 4.0), vec2(ws[i], 72.0));
            if lifted == Some(i) {
                let frames = Rect::from_min_max(pos2(r.left(), r.top() + 28.0), pos2(r.right() - 4.0, r.bottom()));
                let corners = [frames.left_top(), frames.right_top(), frames.right_bottom(), frames.left_bottom(), frames.left_top()];
                painter.extend(Shape::dashed_line(&corners, Stroke::new(2.0, p.control_line), 6.0, 4.0));
            } else {
                block(&painter, p, r, piece, bad.get(i).copied().unwrap_or(false), &self.piece_length_text(i), &self.speed_text(i));
            }
        }
        for i in 1..n {
            let x = bx(i) - 2.0;
            painter.line_segment([pos2(x, view.top() + 24.0), pos2(x, view.bottom())], Stroke::new(2.0, p.muted));
        }
        if let Some((from, grab, gap, px)) = drop {
            let gx = if gap < n { bx(gap) } else { bx(n - 1) + ws[n - 1] };
            painter.rect_filled(Rect::from_min_max(pos2(gx - 4.0, view.top()), pos2(gx, view.bottom())), 2.0, p.accent);
            let r = Rect::from_min_size(pos2(px - grab, view.top()), vec2(ws[from], 76.0));
            painter.add(Shadow { offset: [0, 8], blur: 20, spread: 0, color: Color32::from_black_alpha(115) }.as_shape(r, 4));
            painter.rect_filled(r, 4.0, p.raised);
            block(&painter, p, r.with_min_y(r.top() + 4.0), &pieces[from], bad.get(from).copied().unwrap_or(false), &self.piece_length_text(from), &self.speed_text(from));
        } else if let Some(x) = play_x {
            let x = view.left() + x - scroll;
            painter.line_segment([pos2(x, view.top() + 24.0), pos2(x, view.bottom())], Stroke::new(4.0, p.surface));
            painter.line_segment([pos2(x, view.top() + 24.0), pos2(x, view.bottom())], Stroke::new(2.0, p.ink));
        }

        // its scroll bar: how much of the join is in view
        let (bar, bar_response) = ui.allocate_exact_size(vec2(width, 8.0), if max_scroll > 0.0 { Sense::click_and_drag() } else { Sense::hover() });
        let scroll_name = t!("join-scroll");
        bar_response.widget_info(|| WidgetInfo::labeled(Role::ScrollBar, max_scroll > 0.0, &scroll_name));
        look::element(ui, "join.scroll", scroll_name, &bar_response, max_scroll > 0.0);
        ui.painter().rect_filled(bar, 4.0, p.tint);
        let thumb_w = (bar.width() * (vw / track.max(1.0)).min(1.0)).max(24.0);
        let tx = bar.left() + if max_scroll > 0.0 { (bar.width() - thumb_w) * (scroll / max_scroll) } else { 0.0 };
        let thumb = Rect::from_min_size(pos2(tx, bar.top()), vec2(thumb_w, bar.height()));
        ui.painter().rect_filled(thumb, 4.0, p.muted);
        look::element_rect(ui, "join.view", t!("join-view"), thumb, true);
        if max_scroll > 0.0
            && (bar_response.dragged() || bar_response.clicked())
            && let Some(q) = bar_response.interact_pointer_pos()
        {
            let f = ((q.x - bar.left() - thumb_w / 2.0) / (bar.width() - thumb_w).max(1.0)).clamp(0.0, 1.0);
            self.jview.scroll = f * max_scroll;
        }

        // the stretch around the playhead, across seams; the mouse wheel shows more or less of it
        let (head, _) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
        let span = span_length(self.jview.span, total);
        let span_name = span_text(self.jview.span, total, true);
        detail_head(ui, p, head, &span_name, &t!("legend-seam"));
        let (r, response) = ui.allocate_exact_size(vec2(width, 72.0), Sense::click_and_drag());
        let w0 = self.jview.detail_anchor.unwrap_or_else(|| detail_start(jpos, total, span));
        let w1 = w0 + span;
        let dx = |t: Tick| r.left() + ((t - w0).seconds() / span.seconds()) as f32 * r.width();
        let painter = ui.painter_at(r);
        painter.rect(r, 4.0, p.raised, Stroke::new(1.0, p.line), StrokeKind::Inside);
        let current = at.map(|(i, _)| i);
        let mut keys = Vec::new();
        for (i, piece) in pieces.iter().enumerate() {
            let (s, e) = (starts[i], starts[i] + self.join.shown(i));
            if e <= w0 || s >= w1 {
                continue;
            }
            let Some(vi) = self.index_of(piece.video) else { continue };
            let v = &self.videos[vi];
            let (a, b) = (dx(s.max(w0)), dx(e.min(w1)));
            let label_rect = Rect::from_min_max(pos2(a, r.top()), pos2(b, r.top() + 16.0));
            if current == Some(i) {
                painter.rect_filled(label_rect, 0.0, p.selected);
            }
            let clip = painter.with_clip_rect(label_rect.intersect(r));
            let chip = colours::label(&clip, pos2(a + 4.0, label_rect.center().y), piece.video, Some(piece.part), true, p.ink);
            let text = match current {
                Some(c) if c == i => t!("block-at", time = v.fmt(piece.start + self.join.source(i, jpos - s)), video = piece.video),
                Some(c) if i < c => t!("block-to", time = v.fmt(piece.end), video = piece.video),
                _ => t!("block-from", time = v.fmt(piece.start), video = piece.video),
            };
            clip.text(pos2(chip.right() + 4.0, label_rect.center().y), Align2::LEFT_CENTER, text, look::semibold(11.0), p.ink);
            let tl = &v.movie.timeline;
            let from = tl.keyframes.partition_point(|&k| k < piece.start);
            for &k in tl.keyframes[from..].iter().take_while(|&&k| k < piece.end) {
                let t = s + self.join.joined(i, k - piece.start);
                if t >= w0 && t <= w1 {
                    keys.push(t);
                }
            }
        }
        ruler(&painter, p, r, w0, w1, total, timefmt::shows_hours(total), &dx);
        keyframes(&painter, p, r, keys.into_iter(), &dx);
        let mut free = r.left();
        for &s in starts.iter().skip(1).filter(|&&s| s >= w0 && s <= w1) {
            mark(&painter, p, r, dx(s), &t!("mark-seam", time = fmt(s)), &mut free);
        }
        if n > 0 {
            let hx = dx(jpos);
            painter.line_segment([pos2(hx, r.top()), pos2(hx, r.bottom())], Stroke::new(4.0, p.raised));
            painter.line_segment([pos2(hx, r.top()), pos2(hx, r.bottom())], Stroke::new(2.0, p.ink));
        }
        let name = if span >= total { span_name.clone() } else { t!("detail-join", span = span_name.as_str()) };
        let full = t!("detail-name", span = name.as_str());
        asked += look::timeline(ui, &response, &full, jpos.seconds(), total.seconds(), step, &value);
        if asked != 0 {
            self.press(Command::PlayStep { frames: asked, seconds: 0 });
        }
        look::element(ui, "join.detail", &name, &response, true);
        let turned = wheel_notches(ui, &response);
        for _ in 0..turned.unsigned_abs() {
            self.jview.span = if turned > 0 { span_narrower(self.jview.span, total) } else { span_wider(self.jview.span, total) };
        }
        if response.drag_started() && !pinch {
            self.jview.detail_anchor = Some(w0);
        }
        if pinch {
            self.jview.detail_anchor = None; // a pinch zooms about the playhead, as the wheel does
        }
        if (response.dragged() || response.clicked())
            && !pinch
            && let Some(q) = response.interact_pointer_pos()
        {
            seek = Some(w0 + Tick::from_seconds_f64(f64::from(((q.x - r.left()) / r.width()).clamp(0.0, 1.0)) * span.seconds()));
        }
        if response.drag_stopped() || !response.dragged() {
            self.jview.detail_anchor = None;
        }

        if let Some((from, gap)) = moved {
            self.move_to_gap(from, gap);
        } else if let Some(t) = seek.filter(|_| n > 0) {
            self.press(Command::PlaySeek { at: At::Time(t) });
        }
    }

    /// Piece `from` dropped in gap `gap` (0 before the first): join.move to the place it lands.
    pub(super) fn move_to_gap(&mut self, from: usize, gap: usize) {
        let to = if gap > from { gap - 1 } else { gap };
        if to != from {
            self.press(Command::JoinMove { from: from + 1, to: to + 1 });
        }
    }

    /// `0:10.000`: how long piece `i` plays in the joined video, in its own video's time format.
    pub(super) fn piece_length_text(&self, i: usize) -> String {
        self.piece_video(i).map_or_else(String::new, |vi| self.videos[vi].fmt(self.join.shown(i)))
    }

    /// `2×` or `0.5×` for a retimed piece; empty otherwise.
    pub(super) fn speed_text(&self, i: usize) -> String {
        if self.join.retimed(i) { format!("{}×", speed_number(self.join.speed(i))) } else { String::new() }
    }
}

/// Block widths on the join timeline: in proportion to length and none under `MIN_BLOCK`; at zoom
/// 1 they fill `view` (unless there are too many), and zooming in widens them.
pub(super) fn widths(lens: &[f64], view: f32, zoom: f32) -> Vec<f32> {
    let mut fixed = vec![false; lens.len()];
    let mut k = 0.0;
    for _ in 0..lens.len() {
        let free: f64 = lens.iter().zip(&fixed).filter(|(_, f)| !**f).map(|(l, _)| *l).sum();
        if free <= 0.0 {
            break;
        }
        let narrow = fixed.iter().filter(|f| **f).count() as f64;
        k = (f64::from(view) - f64::from(MIN_BLOCK) * narrow).max(0.0) / free;
        let mut more = false;
        for (l, f) in lens.iter().zip(fixed.iter_mut()) {
            if !*f && l * k < f64::from(MIN_BLOCK) {
                *f = true;
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    lens.iter().map(|l| ((l * k) as f32 * zoom).max(MIN_BLOCK)).collect()
}

/// Where each block starts, how wide it is, and the whole track's width.
pub(super) fn layout(lens: &[f64], view: f32, zoom: f32) -> (Vec<f32>, Vec<f32>, f32) {
    let ws = widths(lens, view, zoom);
    let mut xs = Vec::with_capacity(ws.len());
    let mut x = 0.0;
    for w in &ws {
        xs.push(x);
        x += w;
    }
    (xs, ws, x)
}

/// Zoom by `factor`, keeping the moment `anchor` from the view's left edge where it is: the same
/// part, the same way into it (the narrowest blocks do not grow, so the track does not scale evenly).
pub(super) fn zoom_view(view: &mut JoinView, factor: f32, anchor: f32, lens: &[f64], width: f32) {
    let (xs, ws, _) = layout(lens, width, view.zoom);
    let x = view.scroll + anchor;
    let i = (0..xs.len()).rev().find(|&i| xs[i] <= x).unwrap_or(0);
    let into = ws.get(i).map_or(0.0, |w| ((x - xs[i]) / w).clamp(0.0, 1.0));
    view.zoom = (view.zoom * factor).clamp(1.0, MAX_ZOOM);
    let (xs, ws, _) = layout(lens, width, view.zoom);
    view.scroll = xs.get(i).map_or(0.0, |x| x + into * ws[i] - anchor);
}

/// One part on the join timeline, in `r` (72 high): its label and length, its video's colour, and
/// the frames (an amber edge when it does not match).
pub(super) fn block(painter: &egui::Painter, p: &Palette, r: Rect, piece: &Piece, bad: bool, length: &str, speed: &str) {
    let clip = painter.with_clip_rect(r.intersect(painter.clip_rect()));
    let chip = colours::label(&clip, pos2(r.left() + 1.0, r.top() + 10.0), piece.video, Some(piece.part), false, p.ink);
    let shown = clip.text(pos2(chip.right() + 4.0, r.top() + 10.0), Align2::LEFT_CENTER, length, look::mono(11.0), p.muted);
    if !speed.is_empty() {
        clip.text(pos2(shown.right() + 4.0, r.top() + 10.0), Align2::LEFT_CENTER, speed, look::bold(11.0), p.ink);
    }
    clip.rect_filled(Rect::from_min_max(pos2(r.left(), r.top() + 24.0), pos2(r.right() - 4.0, r.top() + 28.0)), 2.0, colours::video(piece.video));
    let frames = Rect::from_min_max(pos2(r.left(), r.top() + 32.0), pos2(r.right() - 4.0, r.bottom()));
    clip.rect(frames, 4.0, p.tint, Stroke::new(1.0, p.line), StrokeKind::Inside);
    if bad {
        clip.rect_stroke(frames, 4.0, Stroke::new(2.0, p.attn), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_fill_the_view_and_none_is_too_narrow() {
        let ws = widths(&[60.0, 1.0, 39.0], 1000.0, 1.0);
        assert!(ws.iter().all(|&w| w >= MIN_BLOCK), "{ws:?}");
        assert!((ws.iter().sum::<f32>() - 1000.0).abs() < 0.5, "fit fills the view: {ws:?}");
        assert!((ws[0] / ws[2] - 60.0 / 39.0).abs() < 0.01, "the rest in proportion: {ws:?}");
        let zoomed = widths(&[60.0, 1.0, 39.0], 1000.0, 3.0);
        assert!(zoomed.iter().sum::<f32>() > 2000.0, "zooming in widens the track");
        assert_eq!(widths(&[1.0; 20], 1000.0, 1.0), vec![MIN_BLOCK; 20], "too many to fit: each at the least");
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        let lens = [60.0, 1.0, 39.0];
        let mut view = JoinView { zoom: 1.0, scroll: 0.0, drag: None, row_drag: None, detail_anchor: None, span: crate::app::FIRST_SPAN, texture: None, shown: None, asked: None, to_top: false, to_end: false };
        let (xs, ws, _) = layout(&lens, 1000.0, 1.0);
        let anchor = xs[2] + 10.0;
        zoom_view(&mut view, 2.0, anchor, &lens, 1000.0);
        let (xs2, ws2, _) = layout(&lens, 1000.0, 2.0);
        let before = (anchor - xs[2]) / ws[2];
        let after = (view.scroll + anchor - xs2[2]) / ws2[2];
        assert!((before - after).abs() < 1e-4, "the same way into the third part: {before} {after}");
        zoom_view(&mut view, 0.01, anchor, &lens, 1000.0);
        assert_eq!(view.zoom, 1.0, "never narrower than the view");
    }
}
