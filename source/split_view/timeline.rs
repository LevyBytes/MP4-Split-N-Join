//! Split mode's timeline under the picture: the whole recording with each part's tag in its colour,
//! and the detail strip around the playhead, with its ruler, keyframes and split points.

use super::*;

impl App {
    pub(crate) fn split_timeline(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let Some(v) = self.video() else { return };
        let tl = v.movie.timeline.clone();
        let rows = v.rows();
        let points = v.points.clone();
        let (pos, hours, number, step) = (v.pos, v.hours, v.number, v.span);
        let fmt = |t: Tick| timefmt::format(t, hours);
        ui.spacing_mut().item_spacing.y = 8.0;
        let width = ui.available_width();
        // what the strip under the whole recording shows; the mouse wheel over either changes it
        let span = span_length(step, tl.duration);
        let span_name = span_text(step, tl.duration, false);

        // the whole recording
        let (head, _) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
        look::text(ui, head.left_center(), Align2::LEFT_CENTER, t!("timeline-whole", number = number), look::regular(12.0), p.muted);
        let count = if rows.is_empty() { t!("timeline-drag") } else { t!("timeline-parts-drag", parts = rows.len()) };
        look::text(ui, head.right_center(), Align2::RIGHT_CENTER, count, look::regular(12.0), p.muted);
        let (r, response) = ui.allocate_exact_size(vec2(width, 56.0), Sense::click_and_drag());
        let duration = tl.duration.max(Tick(1));
        let x = |t: Tick| r.left() + (t.seconds() / duration.seconds()).clamp(0.0, 1.0) as f32 * r.width();
        let painter = ui.painter_at(r.expand2(vec2(8.0, 4.0)));
        let lane = |a: f32, b: f32| Rect::from_min_max(pos2(a, r.top() + 20.0), pos2(b, r.top() + 28.0));
        let track = Rect::from_min_max(pos2(r.left(), r.top() + 32.0), r.max);
        painter.rect(track, 4.0, p.raised, Stroke::new(1.0, p.line), StrokeKind::Inside);
        for row in &rows {
            let (a, b) = (x(row.start), x(row.end));
            if row.kept {
                let c = (a + b) / 2.0;
                let half = ((b - a) / 2.0).max(3.0);
                painter.rect_filled(lane(c - half, c + half), 2.0, p.accent);
                painter.rect_filled(Rect::from_min_max(pos2(a, track.top() + 1.0), pos2(b, track.bottom() - 1.0)), 0.0, p.selected);
            } else {
                look::hatch(&painter, lane(a, b), p.control_line);
            }
        }
        for &pt in &points {
            let px = x(pt);
            painter.line_segment([pos2(px, r.top() + 16.0), pos2(px, r.bottom())], Stroke::new(4.0, p.surface));
            painter.line_segment([pos2(px, r.top() + 16.0), pos2(px, r.bottom())], Stroke::new(2.0, p.muted));
        }
        // each part's tag (the row above holds the playhead's time): in the part's colour when it is
        // kept, grey when skipped; centred on its part, or moved aside just enough where parts are
        // too narrow for it, with a line from its part. When every tag will not fit, the kept ones.
        let names: Vec<String> = (1..=rows.len()).map(|n| format!("P{n}")).collect();
        let widths: Vec<f32> = names.iter().map(|t| colours::tag_width(&painter, t, true)).collect();
        let all: Vec<usize> = (0..rows.len()).collect();
        let fits = all.iter().map(|&i| widths[i] + TAG_GAP).sum::<f32>() <= track.width() - 4.0;
        let tagged: Vec<usize> = if fits { all } else { all.into_iter().filter(|&i| rows[i].kept).collect() };
        let centres: Vec<f32> = tagged.iter().map(|&i| (x(rows[i].start) + x(rows[i].end)) / 2.0).collect();
        let tag_widths: Vec<f32> = tagged.iter().map(|&i| widths[i]).collect();
        let lefts = spread(&centres, &tag_widths, track.left() + 2.0, track.right() - 2.0, TAG_GAP);
        let ty = track.center().y;
        for (k, &i) in tagged.iter().enumerate() {
            let n = i + 1;
            let tag = Rect::from_min_size(pos2(lefts[k], ty - 8.0), vec2(tag_widths[k], 16.0));
            if (tag.center().x - centres[k]).abs() > 0.5 {
                painter.line_segment([pos2(centres[k], track.top() + 1.0), pos2(tag.center().x, tag.top())], Stroke::new(1.0, p.muted));
            }
            colours::tag(&painter, pos2(tag.left(), ty), &names[i], colours::part_look(n, rows[i].kept, p), true);
            look::element_rect(ui, format!("timeline.part.P{n}"), if rows[i].kept { t!("part-kept-name", n = n) } else { t!("part-skipped-name", n = n) }, tag, true);
        }
        let detail = self.detail_anchor.unwrap_or_else(|| detail_start(pos, tl.duration, span));
        let (w0, w1) = (x(detail), x(detail + span));
        let px = x(pos);
        let window = Rect::from_min_max(pos2(w0.min(px - 6.0), r.top() + 28.0), pos2(w1.max(px + 6.0), r.bottom() + 2.0));
        painter.rect_stroke(window, 4.0, Stroke::new(2.0, p.ink), StrokeKind::Middle);
        look::element_rect(ui, "timeline.view", t!("timeline-view", span = span_name.as_str()), window, true);
        painter.line_segment([pos2(px, r.top() + 12.0), pos2(px, r.bottom() + 4.0)], Stroke::new(4.0, p.surface));
        painter.line_segment([pos2(px, r.top() + 12.0), pos2(px, r.bottom() + 4.0)], Stroke::new(2.0, p.ink));
        painter.add(Shape::convex_polygon(vec![pos2(px - 6.0, r.top() + 4.0), pos2(px + 6.0, r.top() + 4.0), pos2(px, r.top() + 13.0)], p.ink, Stroke::NONE));
        // the time and frame beside the playhead's cap, and the length at the end of the bar
        let row_y = r.top() + 8.0;
        let total = painter.layout_no_wrap(t!("timeline-frames", length = fmt(tl.duration), frames = grouped(tl.frames.len())), look::regular(12.0), p.muted);
        let total_rect = Rect::from_min_size(pos2(r.right() - total.size().x, row_y - total.size().y / 2.0), total.size());
        let frame = tl.frame_index(pos).map_or(0, |i| i + 1);
        let here = painter.layout_no_wrap(t!("timeline-here", time = fmt(pos), frame = grouped(frame)), look::regular(12.0), p.ink);
        let mut hx = px + 10.0;
        if hx + here.size().x > total_rect.left() - 12.0 {
            hx = px - 10.0 - here.size().x; // near the end: on the cap's left
        }
        let here_rect = Rect::from_min_size(pos2(hx.max(r.left()), row_y - here.size().y / 2.0), here.size());
        if !here_rect.expand(6.0).intersects(total_rect) && px + 10.0 < total_rect.left() {
            painter.galley(total_rect.min, total, p.muted);
        }
        painter.galley(here_rect.min, here, p.ink);
        let at = |px: f32| Tick::from_seconds_f64(f64::from(((px - r.left()) / r.width()).clamp(0.0, 1.0)) * duration.seconds());
        // for screen readers: the time and frame, and a frame each way
        let value = t!("timeline-value", time = fmt(pos), frame = grouped(frame));
        let (seconds, length, step) = (pos.seconds(), tl.duration.seconds(), tl.frame_length().seconds());
        let position = t!("timeline-position");
        let mut asked = look::timeline(ui, &response, &position, seconds, length, step, &value);
        look::heard_when_moved(ui, &response, self.playing.is_none());
        look::element(ui, "timeline.overview", position, &response, true);
        let mut turned = wheel_notches(ui, &response);
        let pinch = pinching(ui);
        if (response.dragged() || response.clicked())
            && !pinch
            && let Some(pt) = response.interact_pointer_pos()
        {
            self.press(Command::PlaySeek { at: At::Time(at(pt.x)) });
        } else if let Some(h) = response.hover_pos() {
            response.on_hover_text_at_pointer(fmt(at(h.x)));
        }

        // the stretch around the playhead
        let (head, _) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
        detail_head(ui, p, head, &span_name, &t!("legend-split"));
        let (r, response) = ui.allocate_exact_size(vec2(width, 72.0), Sense::click_and_drag());
        let w0 = self.detail_anchor.unwrap_or_else(|| detail_start(pos, tl.duration, span));
        let w1 = w0 + span;
        let dx = |t: Tick| r.left() + ((t - w0).seconds() / span.seconds()) as f32 * r.width();
        let painter = ui.painter_at(r);
        painter.rect(r, 4.0, p.raised, Stroke::new(1.0, p.line), StrokeKind::Inside);
        let frames = Rect::from_min_max(pos2(r.left(), r.top() + 36.0), r.max);
        for (i, row) in rows.iter().enumerate() {
            if row.end <= w0 || row.start >= w1 {
                continue;
            }
            let (a, b) = (dx(row.start.max(w0)), dx(row.end.min(w1)));
            let label_rect = Rect::from_min_max(pos2(a, r.top()), pos2(b, r.top() + 16.0));
            if row.kept {
                painter.rect_filled(label_rect, 0.0, p.selected);
            } else {
                look::hatch(&painter, Rect::from_min_max(pos2(a, frames.top()), pos2(b, frames.bottom())), p.line_strong);
            }
            let clip = painter.with_clip_rect(label_rect.intersect(r));
            let n = i + 1;
            let tag = colours::tag(&clip, pos2(a + 4.0, label_rect.center().y), &t!("part-tag", n = n), colours::part_look(n, row.kept, p), true);
            // the word only where it fits whole: a part too short for it still shows its state by
            // the tag's colour and the fill or hatch
            let word = clip.layout_no_wrap(if row.kept { t!("keep") } else { t!("skip") }, look::semibold(11.0), if row.kept { p.ink } else { p.muted });
            if tag.right() + 4.0 + word.size().x <= label_rect.right() - 2.0 {
                clip.galley(pos2(tag.right() + 4.0, label_rect.center().y - word.size().y / 2.0), word, p.ink);
            }
        }
        ruler(&painter, p, r, w0, w1, tl.duration, hours, &dx);
        keyframes(&painter, p, r, tl.keyframes.iter().copied().skip_while(|&k| k < w0).take_while(|&k| k <= w1), &dx);
        let mut free = r.left();
        for &pt in points.iter().filter(|&&pt| pt >= w0 && pt <= w1) {
            mark(&painter, p, r, dx(pt), &t!("mark-split", time = fmt(pt)), &mut free);
        }
        let hx = dx(pos);
        painter.line_segment([pos2(hx, r.top()), pos2(hx, r.bottom())], Stroke::new(4.0, p.raised));
        painter.line_segment([pos2(hx, r.top()), pos2(hx, r.bottom())], Stroke::new(2.0, p.ink));
        let name = t!("detail-name", span = span_name.as_str());
        asked += look::timeline(ui, &response, &name, seconds, length, step, &value);
        if asked != 0 {
            self.press(Command::PlayStep { frames: asked, seconds: 0 });
        }
        look::element(ui, "timeline.detail", &span_name, &response, true);
        turned += wheel_notches(ui, &response);
        if response.drag_started() && !pinch {
            self.detail_anchor = Some(w0);
        }
        if pinch {
            self.detail_anchor = None; // a pinch zooms about the playhead, as the wheel does
        }
        if (response.dragged() || response.clicked())
            && !pinch
            && let Some(pt) = response.interact_pointer_pos()
        {
            let t = w0 + Tick::from_seconds_f64(f64::from(((pt.x - r.left()) / r.width()).clamp(0.0, 1.0)) * span.seconds());
            self.press(Command::PlaySeek { at: At::Time(t) });
        }
        if response.drag_stopped() || !response.dragged() {
            self.detail_anchor = None;
        }
        // away from you shows less, toward you more, up to the whole recording
        if let Some(v) = self.video_mut() {
            for _ in 0..turned.unsigned_abs() {
                v.span = if turned > 0 { span_narrower(v.span, tl.duration) } else { span_wider(v.span, tl.duration) };
            }
        }
    }
}

/// What the detail strip shows (`Ten seconds around the playhead`) and the legend of its marks:
/// keyframe, `line` and playhead.
pub(crate) fn detail_head(ui: &egui::Ui, p: &Palette, head: Rect, title: &str, line: &str) {
    look::text(ui, head.left_center(), Align2::LEFT_CENTER, title, look::regular(12.0), p.muted);
    let mut lx = head.right();
    let (playhead, keyframe) = (t!("legend-playhead"), t!("legend-keyframe"));
    for (label, mark) in [(playhead.as_str(), 2), (line, 1), (keyframe.as_str(), 0)] {
        let g = look::text(ui, pos2(lx, head.center().y), Align2::RIGHT_CENTER, label, look::regular(12.0), p.muted);
        let mx = g.left() - 8.0;
        let tick = [pos2(mx, head.top() + 2.0), pos2(mx, head.bottom() - 2.0)];
        match mark {
            0 => diamond(ui.painter(), pos2(mx, head.center().y), 3.5, p.muted),
            1 => {
                ui.painter().line_segment(tick, Stroke::new(2.0, p.muted));
            }
            _ => {
                ui.painter().line_segment(tick, Stroke::new(2.0, p.ink));
            }
        }
        lx = mx - 12.0;
    }
}

/// The time ruler of the detail strip `r`, which shows `w0` to `w1`: a tick and time each second,
/// or each 2, 5, 10, 15 or 30 seconds, minute and so on when the strip shows more than seconds
/// leave room for (their times at least 64 px apart).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ruler(painter: &egui::Painter, p: &Palette, r: Rect, w0: Tick, w1: Tick, end: Tick, hours: bool, dx: &dyn Fn(Tick) -> f32) {
    const STEPS: [i64; 15] = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 18_000];
    let per_second = f64::from(r.width()) / (w1 - w0).seconds().max(1e-9);
    let step = STEPS.iter().copied().find(|&s| s as f64 * per_second >= 64.0).unwrap_or(36_000);
    let mut s = (w0.seconds().max(0.0) / step as f64).ceil() as i64 * step;
    while s as f64 <= w1.seconds() {
        let t = Tick::from_units(s, 1);
        if t > end {
            break;
        }
        let tx = dx(t);
        painter.line_segment([pos2(tx, r.top() + 16.0), pos2(tx, r.top() + 24.0)], Stroke::new(1.0, p.control_line));
        let label = if hours { format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) };
        painter.text(pos2(tx + 4.0, r.top() + 15.0), Align2::LEFT_TOP, label, look::mono(11.0), p.muted);
        s += step;
    }
}

/// The keyframes `times` in the detail strip `r`, no two closer than 6 px (a long stretch has more
/// keyframes than the strip has room for).
pub(crate) fn keyframes(painter: &egui::Painter, p: &Palette, r: Rect, times: impl Iterator<Item = Tick>, dx: &dyn Fn(Tick) -> f32) {
    let mut last = f32::NEG_INFINITY;
    for k in times {
        let kx = dx(k);
        if kx - last >= 6.0 {
            diamond(painter, pos2(kx, r.top() + 31.0), 3.5, p.muted);
            last = kx;
        }
    }
}

/// A split point or seam in the detail strip `r`, at `x`, with its tag where that does not cover
/// the tag before it: `free` is where the next tag may start, and moves past this one.
pub(crate) fn mark(painter: &egui::Painter, p: &Palette, r: Rect, x: f32, tag: &str, free: &mut f32) {
    painter.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(4.0, p.raised));
    painter.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(2.0, p.muted));
    if x + 8.0 < *free {
        return;
    }
    let g = painter.layout_no_wrap(tag.to_owned(), look::mono(11.0), p.ink);
    let rect = Rect::from_min_size(pos2(x + 8.0, r.bottom() - 20.0), vec2(g.size().x + 8.0, 16.0));
    painter.rect(rect, 4.0, p.raised, Stroke::new(1.0, p.control_line), StrokeKind::Inside);
    painter.galley(pos2(rect.left() + 4.0, rect.center().y - g.size().y / 2.0), g, p.ink);
    *free = rect.right() + 4.0;
}

/// The room between two parts' tags on the whole recording.
pub(super) const TAG_GAP: f32 = 2.0;

/// Where tags go along a bar from `left` to `right`, in order: each centred on what it marks
/// (`centres`) where there is room; tags that would cover each other go side by side, `gap`
/// apart, as a group centred (on average) on what they mark. `widths` are the tags' widths.
/// Returns their left edges.
pub(super) fn spread(centres: &[f32], widths: &[f32], left: f32, right: f32, gap: f32) -> Vec<f32> {
    let want = |j: usize| centres[j] - widths[j] / 2.0;
    // each tag's place in its group, and the groups: first tag, last tag, left edge
    let mut offsets = vec![0.0; centres.len()];
    let mut groups: Vec<(usize, usize, f32)> = Vec::new();
    for i in 0..centres.len() {
        groups.push((i, i, want(i)));
        while let [.., (a0, a1, ax), (b0, b1, bx)] = groups[..] {
            let a_width = offsets[a1] + widths[a1];
            if ax + a_width + gap <= bx {
                break;
            }
            for offset in &mut offsets[b0..=b1] {
                *offset += a_width + gap;
            }
            let x = (a0..=b1).map(|j| want(j) - offsets[j]).sum::<f32>() / (b1 - a0 + 1) as f32;
            groups.truncate(groups.len() - 2);
            groups.push((a0, b1, x));
        }
    }
    let mut lefts = vec![0.0; centres.len()];
    for &(first, last, x) in &groups {
        let x = x.min(right - offsets[last] - widths[last]).max(left);
        for (l, offset) in lefts[first..=last].iter_mut().zip(&offsets[first..=last]) {
            *l = x + offset;
        }
    }
    // a group kept on the bar may now meet another: left to right, not over the one before
    let mut least = left;
    for (x, w) in lefts.iter_mut().zip(widths) {
        *x = x.max(least);
        least = *x + w + gap;
    }
    // right to left: not past the right end, nor over the one after
    let mut most = right;
    for (x, w) in lefts.iter_mut().zip(widths).rev() {
        *x = x.min(most - w);
        most = *x - gap;
    }
    lefts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_of_narrow_parts_move_aside_without_covering_each_other() {
        // room for every tag: each sits centred on its part
        assert_eq!(spread(&[50.0, 150.0], &[20.0, 20.0], 0.0, 200.0, 2.0), [40.0, 140.0]);
        // two parts a few px wide side by side, as P2 and P5 of a long recording can be
        let lefts = spread(&[100.0, 103.0, 104.0], &[20.0, 22.0, 22.0], 0.0, 400.0, 2.0);
        for k in 1..lefts.len() {
            assert!(lefts[k] >= lefts[k - 1] + [20.0, 22.0, 22.0][k - 1] + 2.0, "tag {k} covers the one before: {lefts:?}");
        }
        assert!((lefts[0] + 10.0 - 100.0).abs() <= 24.0 && (lefts[2] + 11.0 - 104.0).abs() <= 24.0, "they stay near their parts: {lefts:?}");
        // at the ends of the bar they stay on it
        let lefts = spread(&[1.0, 2.0, 398.0, 399.0], &[20.0; 4], 0.0, 400.0, 2.0);
        assert!(lefts[0] >= 0.0 && lefts[3] + 20.0 <= 400.0, "{lefts:?}");
        assert!(lefts[1] >= lefts[0] + 22.0 && lefts[3] >= lefts[2] + 22.0, "{lefts:?}");
    }
}
