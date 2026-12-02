//! How much of a recording the detail strip shows around the playhead, and the mouse wheel's
//! notches that make it wider or narrower.

use super::*;

/// Where the detail strip, `span` long, starts: centred on the playhead, but never before the
/// start or past the end, so at 0:00 the playhead is at the strip's left edge.
pub(crate) fn detail_start(pos: Tick, duration: Tick, span: Tick) -> Tick {
    let latest = (duration - span).max(Tick::ZERO);
    (pos - Tick(span.0 / 2)).clamp(Tick::ZERO, latest)
}

/// The step of [`SPANS`] that shows all of something `whole` long: how many are shorter.
pub(super) fn whole_step(whole: Tick) -> usize {
    SPANS.iter().take_while(|&&s| Tick::from_units(s, 1) < whole).count()
}

/// How long the detail strip at `step` is, for something `whole` long: never longer than it.
pub(crate) fn span_length(step: usize, whole: Tick) -> Tick {
    if step < whole_step(whole) { Tick::from_units(SPANS[step], 1) } else { whole.max(Tick(1)) }
}

/// A notch of the mouse wheel toward the user: the next longer step, the whole once it is reached.
pub(crate) fn span_wider(step: usize, whole: Tick) -> usize {
    let last = whole_step(whole);
    if step + 1 >= last { WHOLE } else { step + 1 }
}

/// A notch away from the user: the next shorter step (never shorter than the first).
pub(crate) fn span_narrower(step: usize, whole: Tick) -> usize {
    step.min(whole_step(whole)).saturating_sub(1)
}

/// What the detail strip at `step` shows: `Ten seconds around the playhead`, or `The whole
/// recording` (`The whole joined video` when `joined`) once it shows all of it.
pub(crate) fn span_text(step: usize, whole: Tick, joined: bool) -> String {
    if step >= whole_step(whole) {
        return if joined { t!("span-whole-join") } else { t!("span-whole-recording") };
    }
    match SPANS[step] {
        s if s >= 3600 => t!("span-hours", count = s / 3600),
        s if s >= 60 => t!("span-minutes", count = s / 60),
        s => t!("span-seconds", count = s),
    }
}

/// Notches of the mouse wheel turned over `response` this frame, away from the user positive; a
/// trackpad's scrolling counts [`NOTCH`] points to the notch, the remainder kept for the next frame.
pub(crate) fn wheel_notches(ui: &egui::Ui, response: &egui::Response) -> i32 {
    wheel_notches_at(ui, response.id, response.hovered())
}

/// [`wheel_notches`] over something that is not one widget, such as the picture and the bar under
/// it: `over` when the pointer is on it, `id` to keep a trackpad's remainder under.
pub(crate) fn wheel_notches_at(ui: &egui::Ui, id: egui::Id, over: bool) -> i32 {
    if !over {
        return 0;
    }
    let turned: f32 = ui.input(|i| {
        i.events
            .iter()
            .map(|e| match e {
                egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, .. } => delta.y / NOTCH,
                egui::Event::MouseWheel { delta, .. } => delta.y,
                _ => 0.0,
            })
            .sum()
    });
    if turned == 0.0 {
        return 0;
    }
    ui.data_mut(|d| {
        let left = d.get_temp_mut_or_default::<f32>(id.with("wheel"));
        *left += turned;
        let whole = left.trunc();
        *left -= whole;
        whole as i32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ten_second_strip_stays_inside_the_recording() {
        let s = |x: f64| Tick::from_seconds_f64(x);
        let starts = |pos: f64, duration: f64| detail_start(s(pos), s(duration), s(10.0)).seconds();
        assert_eq!(starts(0.0, 100.0), 0.0, "at the start the playhead is at the left edge");
        assert_eq!(starts(3.0, 100.0), 0.0);
        assert_eq!(starts(20.0, 100.0), 15.0, "centred in the middle");
        assert_eq!(starts(98.0, 100.0), 90.0, "at the end the playhead moves right");
        assert_eq!(starts(4.0, 6.0), 0.0, "a recording shorter than the strip");
        assert_eq!(detail_start(s(50.0), s(100.0), s(60.0)).seconds(), 20.0, "a longer strip, centred");
    }

    #[test]
    fn the_wheel_steps_the_strip_to_the_whole_recording_and_back() {
        let whole = Tick::from_seconds_f64(148.0);
        let text = |step: usize| span_text(step, whole, false);
        assert_eq!(text(FIRST_SPAN), "Ten seconds around the playhead");
        let mut step = FIRST_SPAN;
        let mut seen = Vec::new();
        for _ in 0..8 {
            step = span_wider(step, whole);
            seen.push(text(step));
        }
        assert_eq!(seen[..5], ["Twenty seconds around the playhead", "Thirty seconds around the playhead", "One minute around the playhead", "Two minutes around the playhead", "The whole recording"]);
        assert!(seen[5..].iter().all(|t| t == "The whole recording"), "the whole recording is the last step");
        assert_eq!(span_length(step, whole), whole);
        step = span_narrower(step, whole);
        assert_eq!(span_length(step, whole), Tick::from_units(120, 1), "back from the whole: the longest step shorter than it");
        for _ in 0..10 {
            step = span_narrower(step, whole);
        }
        assert_eq!(text(step), "One second around the playhead", "never shorter than the first step");
        // the whole stays the whole while what it shows grows (a join getting longer)
        assert_eq!(span_length(WHOLE, Tick::from_units(5000, 1)), Tick::from_units(5000, 1));
        assert_eq!(span_text(9, Tick::from_units(5000, 1), true), "Ten minutes around the playhead");
        assert_eq!(span_text(12, Tick::from_units(9000, 1), false), "One hour around the playhead");
        assert_eq!(span_text(WHOLE, Tick::from_units(5000, 1), true), "The whole joined video");
    }
}
