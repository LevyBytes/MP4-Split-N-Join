//! The session: ⋯'s Export session… and Import session…, the same as agents' session.export and
//! session.import; a session kept with Remember settings and opened again at start; a video moved
//! beside its session file, or gone; and Check for updates' answers.

use super::*;
use mp4splitnjoin::session::Session;
use mp4splitnjoin::updates::Answer;

/// Command `id` with `args`, as its control runs it; its reply.
fn run(h: &mut egui_kittest::Harness<'static, App>, id: &str, args: serde_json::Value) -> serde_json::Value {
    let reply = h.state_mut().control("run", &json!({"id": id, "args": args})).unwrap_or_else(|e| panic!("{id}: {e}"));
    h.run_steps(4);
    reply
}

/// Two videos, the first split at 3 s and 6 s with its middle part skipped, and a join of V1-P3
/// then V2-P1 shown in Join mode.
fn worked(h: &mut egui_kittest::Harness<'static, App>) {
    run(h, "split.skip", json!({"video": 1, "part": 2}));
    run(h, "join.add", json!({"video": 1, "part": 3}));
    run(h, "join.add", json!({"video": 2, "part": 1}));
    run(h, "mode.join", json!({}));
    run(h, "play.seek", json!({"at": 4.5}));
}

#[test]
fn an_exported_session_imports_as_it_was() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let out = dir().join("session-export");
    let _ = std::fs::remove_dir_all(&out);
    let mut h = two_videos(&dir().join("unused"));
    worked(&mut h);
    let file = out.join("evening.json");
    let reply = run(&mut h, "session.export", json!({"path": file}));
    assert_eq!((reply["videos"].as_u64(), reply["join"].as_u64()), (Some(2), Some(2)), "{reply}");
    let e = h.state_mut().control("run", &json!({"id": "session.export", "args": {"path": file}})).unwrap_err();
    assert!(e.contains("replace: true"), "an existing file is kept unless asked: {e}");
    let saved = Session::read(&file).unwrap();
    assert_eq!(saved.videos.len(), 2);

    // a window with another video open takes the session in its place
    let mut other = opened(&dir().join("unused"));
    other.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
    other.run_steps(2);
    other.get_by_label("Export session…");
    other.get_by_label("Import session…");
    other.key_press(Key::Escape);
    other.run_steps(2);
    let reply = run(&mut other, "session.import", json!({"path": file}));
    assert_eq!(reply["not_found"], json!([]), "{reply}");
    common::until(&mut other, "the joined picture", App::has_picture);
    let state = other.state();
    assert_eq!(state.mode(), Mode::Join);
    assert_eq!(state.tabs().0.len(), 2);
    assert_eq!(state.joined().len(), 2);
    assert!(near(state.join_position().seconds(), 4.5), "{}", state.join_position().seconds());
    run(&mut other, "mode.split", json!({}));
    let first = other.state().tabs().0[0];
    run(&mut other, "video.select", json!({"video": first}));
    let parts = other.state().parts();
    assert_eq!(parts.iter().map(|r| r.kept).collect::<Vec<_>>(), [true, false, true], "split points and Skip come back");
    assert!(near(parts[1].start.seconds(), 3.0) && near(parts[2].start.seconds(), 6.0));
}

#[test]
fn a_session_kept_with_remember_settings_opens_at_start_and_says_what_is_gone() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let out = dir().join("session-kept");
    let _ = std::fs::remove_dir_all(&out);
    let mut h = two_videos(&dir().join("unused"));
    worked(&mut h);
    let file = out.join("kept.json");
    run(&mut h, "session.export", json!({"path": file}));
    let mut kept = Session::read(&file).unwrap();
    kept.videos[1].path = out.join("deleted since.mp4");
    // as the settings file would give it: Remember settings on, with the session (nothing is
    // written, as the test windows never write the settings file)
    let mut start = common::window(None, ThemeChoice::Light, size(), false, move |s| {
        s.remember = true;
        s.session = Some(kept);
    });
    start.run_steps(3);
    start.get_by_role_and_label(Role::Dialog, "Some of the session was left out");
    start.get_by_label_contains("deleted since.mp4: not where the session has it");
    start.get_by_label_contains("1 part of the join was left out with its video.");
    start.get_by_label("OK").click();
    start.run_steps(2);
    common::until(&mut start, "the reopened picture", App::has_picture);
    assert_eq!(start.state().tabs().0.len(), 1);
    assert_eq!(start.state().joined().len(), 1, "V1-P3 is still in the join");
}

#[test]
fn a_video_moved_with_its_session_file_is_found_beside_it() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let moved = dir().join("session-moved");
    let _ = std::fs::remove_dir_all(&moved);
    std::fs::create_dir_all(&moved).unwrap();
    let mut h = opened(&dir().join("unused"));
    run(&mut h, "split.here", json!({"at": 4.0}));
    let file = moved.join("moved.json");
    run(&mut h, "session.export", json!({"path": file}));
    // the folder moved: the recording is now beside the session file, not where it says
    let mut s = Session::read(&file).unwrap();
    let name = s.videos[0].path.file_name().unwrap().to_owned();
    std::fs::copy(&s.videos[0].path, moved.join(&name)).unwrap();
    s.videos[0].path = dir().join("no longer here").join(&name);
    s.write(&file).unwrap();
    let mut other = common::window(None, ThemeChoice::Light, size(), false, |_| {});
    let reply = run(&mut other, "session.import", json!({"path": file}));
    assert_eq!(reply["not_found"], json!([]), "{reply}");
    assert_eq!(other.state().parts().len(), 2, "its split point came with it");
}

#[test]
fn a_file_that_is_not_a_session_changes_nothing() {
    let out = dir().join("session-not");
    std::fs::create_dir_all(&out).unwrap();
    let file = out.join("settings.json");
    std::fs::write(&file, br#"{"theme": "Dark"}"#).unwrap();
    let mut h = common::window(None, ThemeChoice::Light, size(), false, |_| {});
    let e = h.state_mut().control("run", &json!({"id": "session.import", "args": {"path": file}})).unwrap_err();
    assert!(e.contains("not an MP4 Split N Join session"), "{e}");
    let e = h.state_mut().control("run", &json!({"id": "session.export", "args": {"path": out.join("empty.json")}})).unwrap_err();
    assert!(e.contains("no video is open"), "{e}");
}

#[test]
fn check_for_updates_says_what_github_answered_and_links_the_release() {
    let mut h = common::window(None, ThemeChoice::Light, size(), false, |_| {});
    h.get_by_label("More: theme, language, settings, sessions, updates, keys, about").click();
    h.run_steps(2);
    h.get_by_label("Check for updates");
    h.key_press(Key::Escape);
    h.run_steps(2);
    let current = env!("CARGO_PKG_VERSION");
    h.state_mut().show_updates(Answer::Latest);
    h.run_steps(3);
    h.get_by_label(&format!("{current} is the latest version."));
    h.get_by_label("OK").click();
    h.run_steps(2);
    let page = "https://github.com/LevyBytes/MP4-Split-N-Join/releases/tag/v9.0.0";
    h.state_mut().show_updates(Answer::Newer { version: "9.0.0".into(), page: page.into() });
    h.run_steps(3);
    h.get_by_label_contains("Version 9.0.0 is out;");
    h.get_by_label("MP4 Split N Join 9.0.0").click();
    h.step();
    let opened: Vec<String> = h.output().platform_output.commands.iter().filter_map(|c| if let egui::OutputCommand::OpenUrl(u) = c { Some(u.url.clone()) } else { None }).collect();
    assert_eq!(opened, [page]);
    h.get_by_label("OK").click();
    h.run_steps(2);
    h.state_mut().show_updates(Answer::Failed("no network".into()));
    h.run_steps(3);
    h.get_by_label_contains("Couldn't ask GitHub: no network.");
    h.get_by_label("Releases");
}
