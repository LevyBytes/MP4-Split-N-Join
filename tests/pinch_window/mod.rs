//! A two finger pinch does what the mouse wheel does, wherever the wheel acts: spreading the fingers
//! as the wheel turned away from you, a zoom button's step (1.5 times) a notch. Its first finger,
//! which egui also takes for the mouse as egui-winit reports it on Android, neither seeks nor drags.

use super::*;
use egui::{Event, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, pos2};

/// The two fingers at `gap` apart either side of `centre`, as egui-winit reports them: each finger
/// a touch, the first one the pointer too.
fn fingers(h: &mut egui_kittest::Harness<'static, App>, centre: Pos2, gap: f32, phase: TouchPhase) {
    let (a, b) = (pos2(centre.x - gap / 2.0, centre.y), pos2(centre.x + gap / 2.0, centre.y));
    for (id, pos) in [(1, a), (2, b)] {
        h.event(Event::Touch { device_id: TouchDeviceId(7), id: TouchId(id), phase, pos, force: None });
    }
    h.event(Event::PointerMoved(a));
    match phase {
        TouchPhase::Start => h.event(Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }),
        TouchPhase::End => {
            h.event(Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            h.event(Event::PointerGone);
        }
        _ => {}
    }
    h.step();
}

/// A pinch at `centre` from 60 points apart to `times` that, in ten moves, drifting 40 points left
/// as a hand does, so the first finger travels far enough to be a drag were it not the pinch's.
fn pinch(h: &mut egui_kittest::Harness<'static, App>, centre: Pos2, times: f32) {
    pinch_drifting(h, centre, times, -40.0);
}

/// [`pinch`] drifting `drift` points sideways.
fn pinch_drifting(h: &mut egui_kittest::Harness<'static, App>, centre: Pos2, times: f32, drift: f32) {
    let (from, to) = (60.0, 60.0 * times);
    fingers(h, centre, from, TouchPhase::Start);
    for k in 1..=10 {
        let f = k as f32 / 10.0;
        fingers(h, pos2(centre.x + drift * f, centre.y), from + (to - from) * f, TouchPhase::Move);
    }
    fingers(h, pos2(centre.x + drift, centre.y), to, TouchPhase::End);
    h.run_steps(3);
}

#[test]
fn a_pinch_shows_more_or_less_around_the_playhead_and_moves_nothing() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    h.state_mut().go_to_seconds(6.0);
    h.run_steps(3);
    let at = |h: &egui_kittest::Harness<'static, App>| h.state().position().seconds();
    let strip = element(&mut h, "timeline.detail").1.center();

    // spread two steps: ten seconds, five, two (the Play listing's Frame view)
    pinch(&mut h, strip, 1.5 * 1.5);
    assert_eq!(element(&mut h, "timeline.detail").0, "Two seconds around the playhead");
    assert!(near(at(&h), 6.0), "the pinch's first finger did not seek: at {}", at(&h));

    // pinched together over the whole recording's bar: back to five seconds
    let bar = element(&mut h, "timeline.overview").1.center();
    pinch(&mut h, bar, 1.0 / 1.5);
    assert_eq!(element(&mut h, "timeline.detail").0, "Five seconds around the playhead");
    assert!(near(at(&h), 6.0), "at {}", at(&h));

    // over the picture, as the wheel there: spread is away from you, earlier by a tenth of the strip
    let picture = element(&mut h, "picture").1.center();
    pinch(&mut h, picture, 1.5);
    assert!(near(at(&h), 5.5), "at {}", at(&h));
    assert_eq!(element(&mut h, "play.toggle").0, "Play (Space)", "the pinch's first finger did not press play");

    // after a pinch, one finger drags the playhead again
    let strip = element(&mut h, "timeline.detail").1;
    one_finger(&mut h, strip.center(), pos2(strip.left() + 4.0, strip.center().y));
    assert!(at(&h) < 3.6, "dragged to the strip's left end: at {}", at(&h));
}

/// One finger pressed at `from` and dragged to `to`, as egui-winit reports a touch.
fn one_finger(h: &mut egui_kittest::Harness<'static, App>, from: Pos2, to: Pos2) {
    for k in 0..=10 {
        let pos = from + (to - from) * (k as f32 / 10.0);
        let phase = if k == 0 { TouchPhase::Start } else { TouchPhase::Move };
        h.event(Event::Touch { device_id: TouchDeviceId(7), id: TouchId(3), phase, pos, force: None });
        h.event(Event::PointerMoved(pos));
        if k == 0 {
            h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        }
        h.step();
    }
    h.event(Event::Touch { device_id: TouchDeviceId(7), id: TouchId(3), phase: TouchPhase::End, pos: to, force: None });
    h.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.event(Event::PointerGone);
    h.run_steps(3);
}

#[test]
fn a_pinch_zooms_the_join_timeline_and_carries_no_part() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = two_videos(&dir().join("unused"));
    h.key_press(Key::J);
    settle(&mut h);
    h.get_by_label("Add V1-P1, 0:03.000").click();
    h.run_steps(2);
    h.get_by_label("Add V1-P2, 0:03.000").click();
    h.run_steps(3);
    let bar = element(&mut h, "join.scroll").1;
    let share = |h: &mut egui_kittest::Harness<'static, App>| element(h, "join.view").1.width() / bar.width();
    let timeline = element(&mut h, "join.timeline").1;

    // spread over the first block, drifting past the second: a drag would carry the first to the end
    pinch_drifting(&mut h, pos2(timeline.left() + timeline.width() / 4.0, timeline.center().y), 1.5, timeline.width() * 0.7);
    assert!((share(&mut h) - 1.0 / 1.5).abs() < 0.03, "a zoom button's step in: {}", share(&mut h));
    assert_eq!(h.state().joined(), [(1, 1), (1, 2)], "the pinch moved no part");

    // the strip under it: the whole joined video, then five seconds
    let strip = element(&mut h, "join.detail").1.center();
    let start = h.state().join_position().seconds();
    pinch(&mut h, strip, 1.5);
    assert_eq!(element(&mut h, "join.detail").0, "Five seconds around the playhead in the joined video");
    assert!(near(h.state().join_position().seconds(), start), "at {}", h.state().join_position().seconds());
}
