//! The window in Join mode: adding, moving and removing parts, exporting the joined file, the
//! caution tape for parts that do not match or run at another frame rate, the mouse wheel over the
//! join timeline, and Join Parts scrolling when its parts do not fit.

use super::*;

#[test]
fn join_mode_adds_moves_and_removes_parts() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = two_videos(&dir().join("unused"));
    h.get_by_label("Export");
    h.get_by_label("Join Parts: open Join mode (J)").click();
    settle(&mut h);
    assert_eq!(h.state().mode(), Mode::Join);
    h.get_by_label("Export joined video");

    // each button adds its part to the end
    h.get_by_label("Add V1-P2, 0:03.000").click();
    h.run_steps(2);
    h.get_by_label_contains("Add V2-P1, ").click();
    h.run_steps(2);
    h.get_by_label("Add V1-P1, 0:03.000").click();
    h.run_steps(2);
    assert_eq!(h.state().joined(), [(1, 2), (2, 1), (1, 1)]);
    h.get_by_label("Add V1-P2, 0:03.000, already in the join");

    // the part at the playhead (the first) moves later with its button, back with Alt+Left
    h.get_by_label("Move V1-P2 later (Alt+Right)").click();
    h.run_steps(2);
    assert_eq!(h.state().joined(), [(2, 1), (1, 2), (1, 1)]);
    assert!(h.state().join_position() > seconds(5.9), "the playhead stays on the part it was on");
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    h.run_steps(2);
    assert_eq!(h.state().joined(), [(1, 2), (2, 1), (1, 1)]);

    // across a seam with the arrows: the frame before the second part is the last of the first
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    assert!(near(h.state().join_position().seconds(), 3.0), "at the first seam, at {}", h.state().join_position().seconds());
    h.key_press(Key::ArrowLeft);
    h.run_steps(2);
    assert!((h.state().join_position().seconds() - (3.0 - 1.0 / 60.0)).abs() < 1e-3, "at {}", h.state().join_position().seconds());

    // Delete takes out the part at the playhead; each row's button takes out its own
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert_eq!(h.state().joined(), [(2, 1), (1, 1)]);
    h.get_by_label("Remove V1-P1 from the join").click();
    h.run_steps(2);
    assert_eq!(h.state().joined(), [(2, 1)]);

    // J goes back to Split mode; so does a tab, and Export is Split's again
    h.key_press(Key::J);
    settle(&mut h);
    assert_eq!(h.state().mode(), Mode::Split);
    h.key_press(Key::J);
    settle(&mut h);
    assert_eq!(h.state().mode(), Mode::Join);
    h.get_by_label(&format!("V1 {NAME}")).click();
    settle(&mut h);
    assert_eq!(h.state().mode(), Mode::Split);
    h.get_by_label("Export 3 parts");
}

#[test]
fn export_in_join_mode_writes_the_joined_file() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let out = dir().join("joined");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let mut h = two_videos(&out);
    h.key_press(Key::J);
    settle(&mut h);
    h.get_by_label("Add V1-P3, 0:06.000").click();
    h.run_steps(2);
    h.get_by_label_contains("Add V2-P1, ").click();
    h.run_steps(2);
    h.get_by_label("Export joined video").click();
    common::until(&mut h, "the export", |a| !a.exporting() && a.status_text().is_some());
    let status = h.state().status_text().unwrap();
    assert!(status.starts_with("Wrote 1 file to "), "{status}");
    let written: Vec<String> = std::fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(written, ["Gameplay 2026-11-28 21-14-03-joined.mp4"], "named after the first part's video");
    h.get_by_label("Play the file");
}

/// The first recording (12 s at 60 fps) in Join mode with `other` opened as V2 and both added.
fn joined_with(other: &Path) -> egui_kittest::Harness<'static, App> {
    let mut h = opened(&dir().join("unused"));
    h.state_mut().open_file(other);
    h.step();
    common::until(&mut h, "the second picture", App::has_picture);
    h.key_press(Key::J);
    settle(&mut h);
    h.get_by_label_contains("Add V1-P1, ").click();
    h.run_steps(2);
    h.get_by_label_contains("Add V2-P1, ").click();
    h.run_steps(3);
    h
}

#[test]
fn parts_at_another_frame_rate_bring_the_caution_tape_and_the_rate_choice() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = joined_with(&common::recording_at(&dir(), NAME30, 4, "1280x720", 30));
    let tape = "Different frame rates in videos detected, will use";
    h.get_by_label(&format!("{tape} highest: 60 fps. Choose the frame rate"));
    assert!(near(h.state().join_length().seconds(), 14.0), "4 s at 30 fps plays in 2 s: {}", h.state().join_length().seconds());
    h.get_by_label_contains("V2-P1 was recorded at 30 fps: at 60 every frame stays and it plays at 2× speed, without its sound.");

    // Lowest: the 60 fps part plays at half speed
    h.get_by_label("Lowest, 30").click();
    h.run_steps(3);
    h.get_by_label(&format!("{tape} lowest: 30 fps. Choose the frame rate"));
    assert!(near(h.state().join_length().seconds(), 28.0), "{}", h.state().join_length().seconds());

    // the x hides the tape until what it says changes
    h.get_by_label("Hide this notice").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains(tape).is_none(), "hidden");
    h.get_by_label("Highest, 60").click();
    h.run_steps(3);
    h.get_by_label(&format!("{tape} highest: 60 fps. Choose the frame rate"));

    // with one rate left there is nothing to choose
    h.get_by_label("Remove V2-P1 from the join").click();
    h.run_steps(3);
    assert!(h.query_by_label_contains(tape).is_none());
    assert!(h.query_by_label("Highest, 60").is_none());
}

#[test]
fn a_part_that_does_not_match_brings_the_caution_tape() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = joined_with(&common::recording_at(&dir(), SMALL, 4, "640x360", 60));
    let tape = "V2-P1 does not match the other parts: remove it to export. Show V2-P1 in Join Parts";
    h.get_by_label(tape);
    h.get_by_label_contains("V2-P1 is 640 × 360; the other parts are 1280 × 720.");
    h.get_by_label("Export joined video").click();
    h.run_steps(2);
    assert!(!h.state().exporting(), "Export waits until it is removed");
    h.get_by_label("Remove V2-P1 from the join").click();
    h.run_steps(3);
    assert!(h.query_by_label(tape).is_none());
}

#[test]
fn the_mouse_wheel_zooms_the_join_timeline_and_its_scroll_bar_follows() {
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
    assert!((share(&mut h) - 1.0).abs() < 0.01, "all of the join in view: {}", share(&mut h));
    let timeline = element(&mut h, "join.timeline").1;

    // away from you: a zoom button's step in, so two thirds of the join in view
    wheel(&mut h, timeline.center(), 1.0);
    assert!((share(&mut h) - 1.0 / 1.5).abs() < 0.03, "the thumb shows what is in view: {}", share(&mut h));
    assert!(element(&mut h, "join.scroll").2, "and the bar scrolls now");
    wheel(&mut h, timeline.center(), 1.0);
    assert!((share(&mut h) - 1.0 / 2.25).abs() < 0.03, "{}", share(&mut h));

    // toward you: back out to all of it, and no further
    for _ in 0..3 {
        wheel(&mut h, timeline.center(), -1.0);
    }
    assert!((share(&mut h) - 1.0).abs() < 0.01, "{}", share(&mut h));
    assert_eq!(h.state().joined(), [(1, 1), (1, 2)], "turning the wheel moves no part");

    // the strip under it takes the same steps as Split mode's
    let (name, strip, _) = element(&mut h, "join.detail");
    assert_eq!(name, "The whole joined video", "six seconds joined: ten seconds would be all of it");
    wheel(&mut h, strip.center(), 1.0);
    assert_eq!(element(&mut h, "join.detail").0, "Five seconds around the playhead in the joined video");
    wheel(&mut h, strip.center(), -1.0);
    assert_eq!(element(&mut h, "join.detail").0, "The whole joined video");

    // over the picture or the bar under it the wheel moves the playhead: a tenth of the strip
    // (all six seconds) a notch, later toward you
    let start = h.state().join_position().seconds();
    let at = element(&mut h, "picture").1.center();
    wheel(&mut h, at, -1.0);
    assert!(near(h.state().join_position().seconds(), start + 0.6), "at {}", h.state().join_position().seconds());
    let at = element(&mut h, "time").1.center();
    wheel(&mut h, at, 1.0);
    assert!(near(h.state().join_position().seconds(), start), "at {}", h.state().join_position().seconds());
}

/// A click at `at`, for a control whose name another one shares.
fn click_at(h: &mut egui_kittest::Harness<'static, App>, at: egui::Pos2) {
    h.hover_at(at);
    h.step();
    h.drag_at(at);
    h.step();
    h.drop_at(at);
    h.run_steps(3);
}

#[test]
fn a_right_click_in_join_parts_takes_parts_out() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = two_videos(&dir().join("unused"));
    h.key_press(Key::J);
    settle(&mut h);
    for label in ["Add V1-P1, 0:03.000", "Add V1-P2, 0:03.000", "Add V1-P3, 0:06.000", "Add V2-P1, "] {
        h.get_by_label_contains(label).click();
        h.run_steps(3);
    }
    assert_eq!(h.state().joined(), [(1, 1), (1, 2), (1, 3), (2, 1)]);
    // a row by its part and length, as screen readers read it
    let row = |h: &mut egui_kittest::Harness<'static, App>, label: &str| {
        h.get_by_label(&format!("{label}: go to it in the joined video")).click_secondary();
        h.run_steps(3);
    };

    // each row offers what applies where it is: the first has nothing before it
    row(&mut h, "V1-P1, 0:03.000");
    assert!(h.query_by_label("Remove the parts before this one").is_none(), "nothing before the first");
    h.get_by_label("Remove the parts after this one");
    h.get_by_label("Remove all parts from the join");
    h.get_by_label("Remove from the join").click();
    h.run_steps(3);
    assert_eq!(h.state().joined(), [(1, 2), (1, 3), (2, 1)]);
    row(&mut h, "V1-P3, 0:06.000");
    h.get_by_label("Remove the parts after this one").click();
    h.run_steps(3);
    assert_eq!(h.state().joined(), [(1, 2), (1, 3)]);
    row(&mut h, "V1-P3, 0:06.000");
    h.get_by_label("Remove the parts before this one").click();
    h.run_steps(3);
    assert_eq!(h.state().joined(), [(1, 3)]);
    row(&mut h, "V1-P3, 0:06.000");
    assert!(h.query_by_label("Remove the parts after this one").is_none() && h.query_by_label("Remove all parts from the join").is_none(), "the only part: nothing after it, no all");
    h.get_by_label("Remove from the join").click();
    h.run_steps(3);
    assert!(h.state().joined().is_empty());

    // a button in Add parts for a part in the join takes it out with its right click
    h.get_by_label("Add V1-P2, 0:03.000").click();
    h.run_steps(3);
    h.get_by_label("Add V1-P2, 0:03.000, already in the join").click_secondary();
    h.run_steps(3);
    let at = element(&mut h, "join.add.V1-P2.remove").1.center();
    click_at(&mut h, at);
    assert!(h.state().joined().is_empty());
    h.get_by_label("Add V1-P2, 0:03.000");
}

#[test]
fn add_parts_stays_put_while_the_join_grows_and_each_part_scrolls_on_its_own() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    let run = |h: &mut egui_kittest::Harness<'static, App>, id: &str, args: serde_json::Value| {
        h.state_mut().control("run", &json!({"id": id, "args": args})).unwrap_or_else(|e| panic!("{id}: {e}"));
    };
    // 24 parts of half a second: more than Join Parts has room for
    run(&mut h, "cut.exact", json!({}));
    for k in 1..24 {
        run(&mut h, "split.here", json!({"video": 1, "at": f64::from(k) * 0.5}));
    }
    run(&mut h, "mode.join", json!({}));
    settle(&mut h);
    let on_screen = |h: &mut egui_kittest::Harness<'static, App>, id: &str| elements(h, id).iter().any(|e| e.0 == id);
    let buttons = |h: &mut egui_kittest::Harness<'static, App>| elements(h, "join.add.V1-P").into_iter().map(|e| (e.0, e.2)).collect::<Vec<_>>();
    let (before, save) = (buttons(&mut h), element(&mut h, "save_to.change").1);

    // adding from the buttons grows the list above them; every button stays where it was, the
    // ones added marked, and the list shows the part just added
    for part in [1, 2, 3, 5, 8, 13, 21] {
        h.get_by_label(&format!("Add V1-P{part}, 0:00.500")).click();
        h.run_steps(3);
    }
    assert_eq!(buttons(&mut h), before, "Add parts' buttons stay where they were");
    assert_eq!(element(&mut h, "save_to.change").1, save, "Save to stays put");
    h.get_by_label("Add V1-P21, 0:00.500, already in the join");
    h.get_by_label("Add V1-P4, 0:00.500");
    // the list's scrolling is animated
    settle(&mut h);
    assert!(on_screen(&mut h, "join.row.7"), "the list scrolled to the part just added");

    // all 24 in the join: the list scrolls on its own, and Add parts on its own
    for part in 1..=24 {
        run(&mut h, "join.add", json!({"video": 1, "part": part}));
    }
    settle(&mut h);
    assert_eq!(buttons(&mut h), before, "still where they were");
    let rows = |h: &mut egui_kittest::Harness<'static, App>| elements(h, "join.row.").into_iter().filter(|e| !e.0.contains(".remove")).map(|e| e.0).collect::<Vec<_>>();
    let list = element(&mut h, "join.row.7").1;
    wheel(&mut h, list.center(), 40.0);
    assert!(on_screen(&mut h, "join.row.1"), "the list scrolled to its top");
    wheel(&mut h, list.center(), -60.0);
    assert!(on_screen(&mut h, "join.row.31") && !on_screen(&mut h, "join.row.1"), "and to its end: {:?}", rows(&mut h));
    assert_eq!(buttons(&mut h), before, "the list's scrolling leaves Add parts alone");
    let shown = rows(&mut h);
    wheel(&mut h, before[0].1.center(), -40.0);
    assert!(on_screen(&mut h, "join.add.V1-P24"), "Add parts scrolls to its last part");
    assert_eq!(rows(&mut h), shown, "and leaves the list alone");
    assert_eq!(element(&mut h, "save_to.change").1, save);
}
