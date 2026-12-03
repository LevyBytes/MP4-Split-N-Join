//! The window as screen readers get it: each timeline's time and frame with a frame each way for
//! their adjust gestures, each part's range, the right column's width in words, the window in
//! reading order, and an open dialog alone.

use egui_kittest::kittest::NodeT;

use super::*;

/// The names in the window, in the order a screen reader moves through them.
fn reading(h: &egui_kittest::Harness<'static, App>) -> Vec<String> {
    fn walk(n: egui_kittest::Node<'_>, out: &mut Vec<String>) {
        out.extend(n.accesskit_node().label().filter(|l| !l.is_empty()));
        for c in n.children() {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    walk(h.root(), &mut out);
    out
}

#[test]
fn timelines_read_their_time_and_frame_and_step_a_frame_each_way() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    for t in [3.0, 6.0] {
        h.state_mut().go_to_seconds(t);
        h.step();
        h.key_press(Key::S);
        h.step();
    }
    h.state_mut().go_to_seconds(4.5);
    h.run_steps(2);
    let at = |h: &egui_kittest::Harness<'static, App>| h.state().position().seconds();
    assert_eq!(h.get_by_label("Position in the recording").value().as_deref(), Some("0:04.500, frame 271"));
    assert_eq!(h.get_by_label_contains("around the playhead").value().as_deref(), Some("0:04.500, frame 271"));

    h.get_by_label("Position in the recording").increment_accesskit();
    h.run_steps(2);
    assert!(near(at(&h), 4.5 + 1.0 / 60.0), "a frame on, at {}", at(&h));
    assert_eq!(h.get_by_label("Position in the recording").value().as_deref(), Some("0:04.517, frame 272"));
    h.get_by_label_contains("around the playhead").decrement_accesskit();
    h.run_steps(2);
    assert!(near(at(&h), 4.5), "a frame back, at {}", at(&h));

    // each part says where it is
    h.get_by_label("Part 1, 0:00.000 to 0:03.000: go to its start");
    h.get_by_label("Part 3, 0:06.000 to 0:12.000: go to its start");
}

#[test]
fn the_splitter_reads_as_the_right_column_s_width_in_percent() {
    // egui names it "Resize panel" in English and gives a fraction
    let mut h = common::window(None, ThemeChoice::Light, size(), false, |_| {});
    h.run_steps(2);
    let splitter = h.get_by_role(Role::Splitter);
    assert_eq!(splitter.accesskit_node().label().as_deref(), Some("Right column width"));
    let value = splitter.value().unwrap_or_default();
    let percent = value.strip_suffix(" percent").and_then(|p| p.parse::<u32>().ok());
    assert!(percent.is_some_and(|p| (10..=60).contains(&p)), "{value}");
    // egui's click does nothing on this panel's edge, so it is not offered
    assert!(!splitter.accesskit_node().data().supports_action(egui::accesskit::Action::Click));
}

#[test]
fn screen_readers_read_the_window_as_it_is_drawn_and_a_dialog_alone() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    h.state_mut().go_to_seconds(3.0);
    h.step();
    h.key_press(Key::S);
    h.run_steps(2);
    let names = reading(&h);
    let at = |name: &str| names.iter().position(|n| n.starts_with(name)).unwrap_or_else(|| panic!("no `{name}` in {names:?}"));
    // the toolbar from the left, the picture, the buttons under it, the timelines, then the parts
    let order = ["Open a recording", "V1 ", "Export 2 parts", "More:", "Video picture", "Split here", "Position in the recording", "Part 1, ", "Part 2, ", "Join Parts"];
    let places: Vec<usize> = order.iter().map(|n| at(n)).collect();
    assert!(places.is_sorted(), "{order:?} at {places:?} in {names:?}");

    // the Keys dialog: all a screen reader finds while it is open
    let hidden = |h: &egui_kittest::Harness<'static, App>| h.get_by_label("Split here (S)").accesskit_node().is_hidden();
    assert!(!hidden(&h));
    h.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
    h.run_steps(3);
    h.get_by_label("Keys").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Dialog, "Keys");
    assert!(hidden(&h), "the window behind the dialog is left out");
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(!hidden(&h), "and back once it is closed");
}
