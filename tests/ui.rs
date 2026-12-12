//! The window, drawn without a window on screen and driven through its accessibility names, the
//! way a screen reader sees it: open a recording, split it with S and with Split here, skip parts
//! with K and with the Keep pill, type a time, cut at keyframes, and export the "-01" file; open a
//! second recording in its own tab, choose between them, and in Join mode add, move and remove
//! parts and export the joined file; turn the mouse wheel over the timelines; see each part's tag in
//! its colour, and skipped parts grey in Add parts.
//!
//! The recordings are made with ffmpeg; without it on PATH those tests say so and pass, except on
//! CI, where they fail. Nothing here presses play, so no sound is played.
//!
//! - `join_window/`: the window in Join mode.
//! - `pinch_window/`: a two finger pinch doing what the mouse wheel does.
//! - `session_window/`: sessions exported, imported and kept, and Check for updates.
//! - `bridge/`: an agent working this window through the `--control` bridge.

mod bridge;
mod common;
mod join_window;
mod pinch_window;
mod reader_window;
#[path = "agents/session.rs"]
mod session;
mod session_window;

use std::path::{Path, PathBuf};

use egui::accesskit::Role;
use egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use mp4splitnjoin::app::{App, Decoding, Mode};
use mp4splitnjoin::settings::{Recent, ThemeChoice};
use serde_json::json;

const NAME: &str = "Gameplay 2026-11-28 21-14-03.mp4";
const NAME2: &str = "Gameplay 2026-11-29 20-00-00.mp4";
const NAME30: &str = "Gameplay 2026-11-30 19-00-00.mp4";
const SMALL: &str = "Gameplay 2026-11-30 20-00-00.mp4";

fn dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("ui")
}

fn size() -> egui::Vec2 {
    vec2(1280.0, 800.0)
}

/// The window with the recording opened from the recent list (no file dialog).
fn opened(save_to: &Path) -> egui_kittest::Harness<'static, App> {
    let src = common::recording(&dir(), NAME, 12);
    let save_to = save_to.to_path_buf();
    let mut h = common::window(None, ThemeChoice::Light, size(), false, move |s| {
        s.recent = vec![Recent { path: src, duration_ms: 12_000, bytes: 1, opened: 0 }];
        s.save_dir = Some(save_to);
    });
    h.get_by_label(&format!("Open {NAME}")).click();
    common::until(&mut h, "the first picture", App::has_picture);
    h
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The first recording (12 s) split at 3 s and 6 s, and a second one (6 s) opened in a second tab.
fn two_videos(save_to: &Path) -> egui_kittest::Harness<'static, App> {
    let mut h = opened(save_to);
    for t in [3.0, 6.0] {
        h.state_mut().go_to_seconds(t);
        h.step();
        h.key_press(Key::S);
        h.step();
    }
    let second = common::recording(&dir(), NAME2, 6);
    h.state_mut().open_file(&second);
    h.step();
    common::until(&mut h, "the second picture", App::has_picture);
    h
}

/// Long enough for the Join Parts slide (0.2 s) to finish.
fn settle(h: &mut egui_kittest::Harness<'static, App>) {
    h.run_steps(30);
}

#[test]
fn empty_window_offers_open_and_nothing_to_export() {
    let mut h = common::window(None, ThemeChoice::Dark, size(), false, |s| {
        s.recent = vec![Recent { path: dir().join("gone.mp4"), duration_ms: 65_000, bytes: 2_000_000, opened: 0 }];
    });
    h.run_steps(3);
    h.get_by_label("Open a recording…");
    h.get_by_label("Open a recording (Ctrl+O)");
    h.get_by_label("Open gone.mp4");
    h.get_by_label("Export").click();
    h.run_steps(2);
    assert!(!h.state().exporting());
    assert!(h.state().parts().is_empty());
}

#[test]
fn remember_settings_is_off_until_turned_on_in_more() {
    let mut h = common::window(None, ThemeChoice::Light, size(), false, |_| {});
    assert!(!h.state().remembers_settings(), "off at first: nothing is written beside the program");
    for on in [true, false] {
        h.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
        h.run_steps(2);
        h.get_by_label("Remember settings").click();
        h.run_steps(2);
        assert_eq!(h.state().remembers_settings(), on);
        h.key_press(Key::Escape);
        h.run_steps(2);
    }
}

#[test]
fn language_follows_the_system_until_one_is_chosen_in_its_dialog() {
    let mut h = common::window(None, ThemeChoice::Light, size(), false, |s| s.language = None);
    let system = if cfg!(windows) { "Windows display language" } else { "The system's language" };
    for (label, chosen) in [("English", Some("en")), (system, None)] {
        h.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
        h.run_steps(2);
        // the menu names the dialog; the languages are in it, not in the menu
        assert!(h.query_by_label(label).is_none(), "{label} is in the dialog, not the menu");
        h.get_by_label("Language…").click();
        h.run_steps(3);
        h.get_by_label(label).click();
        h.run_steps(2);
        assert_eq!(h.state().language_choice(), chosen, "{label}");
        h.get_by_label("OK").click();
        h.run_steps(2);
        assert!(h.query_by_label(label).is_none(), "OK closes the dialog");
    }
    // every pack built in is offered by its own name, English first
    assert_eq!(mp4splitnjoin::language::available()[0], ("en", "English".to_owned()));
}

#[test]
fn about_tells_the_story_and_links_its_sources_and_support() {
    let _drawing = common::drawing();
    // decoding as the program says it on Windows, where Media Foundation decodes in hardware
    let mut h = common::window_decoding(Decoding::Hardware("Media Foundation".into()), None, ThemeChoice::Light, size(), true, |_| {});
    h.run_steps(3);
    h.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
    h.run_steps(2);
    h.get_by_label("About").click();
    // a new window is measured unseen in its next frame; from the frame it is first shown it
    // stays put, so a click lands where its links were drawn
    h.run_steps(3);
    let shown = h.get_by_label("OK").rect();
    h.step();
    assert_eq!(h.get_by_label("OK").rect(), shown, "About moved after it was first shown");
    h.get_by_label_contains("This project is inspired by MP4Splitter from");
    h.get_by_label_contains("and my favorite: no transcoding.");
    assert!(h.query_by_label_contains("Part colours").is_none(), "the part colours are the project's own: About credits no one for them");
    picture(&mut h, "about.png");
    // each link asks for its address to be opened in a new tab (the test window opens no browser)
    let links = [("MP4Tools", "https://sourceforge.net/projects/mp4joiner/"), ("github.com/LevyBytes/MP4-Split-N-Join", "https://github.com/LevyBytes/MP4-Split-N-Join"), ("Patreon", "https://www.patreon.com/LevyBytes"), ("Buy Me a Coffee", "https://buymeacoffee.com/LevyBytes"), ("FilmCraft", "https://github.com/storytold/filmcraft"), ("craft-libs", "https://github.com/storytold/craft-libs"), ("Media Foundation", "https://learn.microsoft.com/windows/win32/medfound/microsoft-media-foundation-sdk")];
    for (label, url) in links {
        h.get_by_label(label).click();
        h.step();
        let opened: Vec<(String, bool)> = h.output().platform_output.commands.iter().filter_map(|c| if let egui::OutputCommand::OpenUrl(o) = c { Some((o.url.clone(), o.new_tab)) } else { None }).collect();
        assert_eq!(opened, [(url.to_owned(), true)], "{label}");
    }
}

#[test]
fn split_skip_and_export_write_numbered_parts() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let out = dir().join("export");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let mut h = opened(&out);
    assert!(h.state().parts().is_empty());

    // S splits at the frame shown; so does Split here
    h.state_mut().go_to_seconds(3.0);
    h.step();
    h.key_press(Key::S);
    h.step();
    h.state_mut().go_to_seconds(6.0);
    h.step();
    h.get_by_label("Split here (S)").click();
    h.run_steps(2);
    let parts = h.state().parts();
    assert_eq!(parts.len(), 3, "{parts:?}");
    assert!(near(parts[0].end.seconds(), 3.0) && near(parts[1].end.seconds(), 6.0), "{parts:?}");
    assert!(parts.iter().all(|p| p.kept));
    assert_eq!(h.get_by_label("Position").value().as_deref(), Some("0:06.000"), "under an hour, times show no hour");

    // K skips the part at the playhead (part 3); the pill skips part 1
    h.key_press(Key::K);
    h.step();
    h.get_by_label("Keep part 1 (K for the part at the playhead)").click();
    h.run_steps(2);
    let kept: Vec<bool> = h.state().parts().iter().map(|p| p.kept).collect();
    assert_eq!(kept, [false, true, false]);

    h.get_by_label("Export 1 part").click();
    common::until(&mut h, "the export", |a| !a.exporting() && a.status_text().is_some());
    let status = h.state().status_text().unwrap();
    assert!(status.starts_with("Wrote 1 file to "), "{status}");
    let mut written: Vec<String> = std::fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    written.sort();
    assert_eq!(written, ["Gameplay 2026-11-28 21-14-03-01.mp4"]);
    h.get_by_label("Show in folder");
    h.get_by_label("Play first file");
}

#[test]
fn up_down_and_the_outer_buttons_jump_between_split_points() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    let at = |h: &egui_kittest::Harness<'static, App>| h.state().position().seconds();
    // no split points yet: the start and the last frame
    h.key_press(Key::ArrowDown);
    h.step();
    assert!((at(&h) - (12.0 - 1.0 / 60.0)).abs() < 1e-3, "last frame, at {}", at(&h));
    h.key_press(Key::ArrowUp);
    h.step();
    assert!(near(at(&h), 0.0), "first frame, at {}", at(&h));

    for t in [3.0, 6.0] {
        h.state_mut().go_to_seconds(t);
        h.step();
        h.key_press(Key::S);
        h.step();
    }
    h.state_mut().go_to_seconds(4.5);
    h.step();
    h.key_press(Key::ArrowUp);
    h.step();
    assert!(near(at(&h), 3.0), "at {}", at(&h));
    h.key_press(Key::ArrowUp);
    h.step();
    assert!(near(at(&h), 0.0), "at {}", at(&h));
    h.get_by_label("Next split point (Down)").click();
    h.run_steps(2);
    assert!(near(at(&h), 3.0), "at {}", at(&h));
    h.get_by_label("Next split point (Down)").click();
    h.run_steps(2);
    assert!(near(at(&h), 6.0), "at {}", at(&h));
    h.get_by_label("Previous split point (Up)").click();
    h.run_steps(2);
    assert!(near(at(&h), 3.0), "at {}", at(&h));
}

#[test]
fn typed_times_and_keyframe_cutting_move_the_playhead() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));

    let field = h.get_by_label("Position");
    field.focus();
    h.step();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.step();
    h.get_by_label("Position").type_text("5.5");
    h.step();
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(near(h.state().position().seconds(), 5.5), "typed 5.5, at {}", h.state().position().seconds());

    // a keyframe every 2 s: Keyframe moves to the one at or before, and the arrows go keyframe by keyframe
    h.get_by_label("Keyframe").click();
    h.run_steps(2);
    assert!(near(h.state().position().seconds(), 4.0), "at {}", h.state().position().seconds());
    h.key_press(Key::ArrowRight);
    h.step();
    assert!(near(h.state().position().seconds(), 6.0), "at {}", h.state().position().seconds());

    // Exact frame steps one frame (1/60 s)
    h.get_by_label("Exact frame").click();
    h.step();
    h.key_press(Key::ArrowRight);
    h.step();
    assert!((h.state().position().seconds() - (6.0 + 1.0 / 60.0)).abs() < 1e-3, "at {}", h.state().position().seconds());
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    h.step();
    assert!((h.state().position().seconds() - (5.0 + 1.0 / 60.0)).abs() < 1e-3, "at {}", h.state().position().seconds());
}

#[test]
fn each_video_gets_a_tab_and_keeps_its_own_split_points() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = two_videos(&dir().join("unused"));
    assert_eq!(h.state().tabs(), (vec![1, 2], Some(2)), "the second video opens in a tab of its own, shown");
    assert!(h.state().parts().is_empty(), "the second video has no split points");

    // its tab shows the first again, with its parts as they were
    h.get_by_label(&format!("V1 {NAME}")).click();
    h.run_steps(2);
    assert_eq!(h.state().tabs().1, Some(1));
    assert_eq!(h.state().parts().len(), 3);

    // Split Parts lists the open videos to choose from
    h.get_by_label("Split Parts of V1; choose another video").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::ListBoxOption, &format!("V2 {NAME2}")).click();
    h.run_steps(2);
    assert_eq!(h.state().tabs().1, Some(2));

    // Ctrl+Tab goes on to the next tab, round to the first
    h.key_press_modifiers(Modifiers::COMMAND, Key::Tab);
    h.run_steps(2);
    assert_eq!(h.state().tabs().1, Some(1));

    // opening a file that is open shows its tab
    let second = common::recording(&dir(), NAME2, 6);
    h.state_mut().open_file(&second);
    h.run_steps(2);
    assert_eq!(h.state().tabs(), (vec![1, 2], Some(2)));
}

fn seconds(s: f64) -> filmcraft_time::Tick {
    filmcraft_time::Tick::from_seconds_f64(s)
}

/// The window's controls whose ids start with `prefix`, as agents see them: id, name, place and
/// whether enabled (of the frame drawn last).
fn elements(h: &mut egui_kittest::Harness<'static, App>, prefix: &str) -> Vec<(String, String, egui::Rect, bool)> {
    let list = h.state_mut().control("ui.elements", &json!({"prefix": prefix})).unwrap();
    list["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let r: Vec<f32> = e["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
            (e["id"].as_str().unwrap().to_owned(), e["label"].as_str().unwrap().to_owned(), egui::Rect::from_min_size(egui::pos2(r[0], r[1]), vec2(r[2], r[3])), e["enabled"].as_bool().unwrap())
        })
        .collect()
}

/// The control `id`: its name, place and whether enabled.
fn element(h: &mut egui_kittest::Harness<'static, App>, id: &str) -> (String, egui::Rect, bool) {
    elements(h, id).into_iter().find(|e| e.0 == id).map(|e| (e.1, e.2, e.3)).unwrap_or_else(|| panic!("no {id} on screen"))
}

/// `notches` of the mouse wheel with the pointer at `at`: away from you when positive, toward you
/// when negative.
fn wheel(h: &mut egui_kittest::Harness<'static, App>, at: egui::Pos2, notches: f32) {
    h.hover_at(at);
    h.step();
    h.event(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: vec2(0.0, notches), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Modifiers::NONE });
    // egui spreads a notch over several frames
    h.run_steps(40);
}

/// The window drawn with wgpu (for pictures), dark, with the 12 s recording open.
fn opened_drawn() -> egui_kittest::Harness<'static, App> {
    let src = common::recording(&dir(), NAME, 12);
    let mut h = common::window(Some(src), ThemeChoice::Dark, size(), true, |s| s.save_dir = Some(dir().join("unused")));
    common::until(&mut h, "the first picture", App::has_picture);
    h
}

fn picture(h: &mut egui_kittest::Harness<'static, App>, name: &str) {
    let shots = dir().join("shots");
    std::fs::create_dir_all(&shots).unwrap();
    h.render().unwrap().save(shots.join(name)).unwrap();
}

#[test]
fn the_mouse_wheel_shows_more_or_less_around_the_playhead_and_the_bubble_follows() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let _drawing = common::drawing();
    let mut h = opened_drawn();
    h.state_mut().go_to_seconds(6.0);
    h.run_steps(3);
    let bar = element(&mut h, "timeline.overview").1;
    let share = |h: &mut egui_kittest::Harness<'static, App>| element(h, "timeline.view").1.width() / bar.width();
    let (name, strip, _) = element(&mut h, "timeline.detail");
    assert_eq!(name, "Ten seconds around the playhead");
    assert!((share(&mut h) - 10.0 / 12.0).abs() < 0.02, "the bubble covers ten of the twelve seconds: {}", share(&mut h));

    // toward you: more; twenty seconds is longer than the recording, so all of it
    wheel(&mut h, strip.center(), -1.0);
    assert_eq!(element(&mut h, "timeline.detail").0, "The whole recording");
    assert!((share(&mut h) - 1.0).abs() < 0.02, "the bubble covers the bar: {}", share(&mut h));
    h.get_by_label("The whole recording: click or drag to move the playhead; the mouse wheel shows more or less");
    picture(&mut h, "split-whole.png");

    // away from you, over the whole recording's bar too: back to ten seconds, then five
    wheel(&mut h, bar.center(), 1.0);
    assert_eq!(element(&mut h, "timeline.detail").0, "Ten seconds around the playhead");
    wheel(&mut h, strip.center(), 1.0);
    assert_eq!(element(&mut h, "timeline.detail").0, "Five seconds around the playhead");
    assert!((share(&mut h) - 5.0 / 12.0).abs() < 0.02, "the bubble covers five seconds: {}", share(&mut h));
}

#[test]
fn the_mouse_wheel_over_the_picture_or_its_bar_moves_the_playhead_a_tenth_of_the_strip() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let mut h = opened(&dir().join("unused"));
    h.state_mut().go_to_seconds(6.0);
    h.run_steps(3);
    let at = |h: &egui_kittest::Harness<'static, App>| h.state().position().seconds();
    let (picture, time) = (element(&mut h, "picture").1, element(&mut h, "time").1);

    // toward you: later, a second of the ten second strip a notch; over the bar under it too
    wheel(&mut h, picture.center(), -1.0);
    assert!(near(at(&h), 7.0), "at {}", at(&h));
    wheel(&mut h, time.center(), 2.0);
    assert!(near(at(&h), 5.0), "away from you: earlier, at {}", at(&h));

    // the strip at five seconds: half a second a notch; and never past the end
    let strip = element(&mut h, "timeline.detail").1.center();
    wheel(&mut h, strip, 1.0);
    assert_eq!(element(&mut h, "timeline.detail").0, "Five seconds around the playhead");
    wheel(&mut h, picture.center(), -1.0);
    assert!(near(at(&h), 5.5), "at {}", at(&h));
    wheel(&mut h, picture.center(), -40.0);
    assert!(near(at(&h), 12.0 - 1.0 / 60.0), "the last frame, at {}", at(&h));
}

#[test]
fn every_part_has_its_tag_in_its_colour_and_skipped_parts_are_grey_in_add_parts() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let _drawing = common::drawing();
    let mut h = opened_drawn();
    // a part a tenth of a second long beside the others, as a short kept part of a long recording
    for t in [3.0, 3.1, 6.0] {
        h.state_mut().go_to_seconds(t);
        h.step();
        h.key_press(Key::S);
        h.step();
    }
    h.get_by_label("Keep part 1 (K for the part at the playhead)").click();
    h.run_steps(2);
    h.get_by_label("Keep part 3 (K for the part at the playhead)").click();
    h.run_steps(3);
    let tags = elements(&mut h, "timeline.part.");
    let names: Vec<&str> = tags.iter().map(|t| t.1.as_str()).collect();
    assert_eq!(names, ["Part 1, skipped", "Part 2, kept", "Part 3, skipped", "Part 4, kept"], "every part has a tag, the narrow kept one too");
    for pair in tags.windows(2) {
        assert!(pair[0].2.right() < pair[1].2.left(), "tags cover each other: {tags:?}");
    }
    let bar = element(&mut h, "timeline.overview").1;
    let part2 = bar.left() + bar.width() * (3.05 / 12.0);
    assert!((tags[1].2.center().x - part2).abs() < 30.0, "P2's tag is beside its part: {:?} for {part2}", tags[1].2);
    picture(&mut h, "split-tags.png");

    // Join mode: the skipped parts are grey and are not added; the kept ones are
    h.key_press(Key::J);
    settle(&mut h);
    let (name, _, enabled) = element(&mut h, "join.add.V1-P1");
    assert_eq!((name.as_str(), enabled), ("Add V1-P1, 0:03.000, skipped in Split Parts", false));
    h.get_by_label("Add V1-P1, 0:03.000, skipped in Split Parts").click();
    h.run_steps(2);
    assert!(h.state().joined().is_empty(), "a skipped part is not added");
    h.get_by_label("Add V1-P2, 0:00.100").click();
    h.run_steps(2);
    h.get_by_label("Add V1-P4, 0:06.000").click();
    h.run_steps(3);
    assert_eq!(h.state().joined(), [(1, 2), (1, 4)]);
    picture(&mut h, "join-add-parts.png");
}
