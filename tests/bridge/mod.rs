//! An agent working the open window through the bridge: the window (drawn off screen, as the other
//! window tests are) listens on its pipe as `--control` makes it, and the agent's own
//! `mp4splitnjoin --mcp --bridge` drives it: opens a recording, clicks Split here, presses K, types
//! a time, opens Join mode (where the part K skipped cannot be added), keeps it again, adds both
//! parts, drags one along the timeline, takes a screenshot and exports the join.

use std::io::{BufRead, BufReader, Write};

use egui_kittest::Harness;
use mp4splitnjoin::app::App;
use mp4splitnjoin::pipe;
use mp4splitnjoin::settings::ThemeChoice;
use serde_json::{Value, json};

use crate::session::{Session, meta, unbase64};
use crate::{NAME, common, dir, size};

/// One frame of the window, with the next step of the agent's input.
fn pump<'a>(h: &'a mut Harness<'static, App>) -> impl FnMut() + 'a {
    move || {
        for e in h.state_mut().synthetic_step() {
            h.event(e);
        }
        h.step();
    }
}

#[test]
fn an_agent_works_the_open_window_through_the_bridge() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let src = common::recording(&dir(), NAME, 12);
    let folder = dir().join("bridge");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let _drawing = common::drawing();
    let mut h = common::window(None, ThemeChoice::Light, size(), true, |_| {});
    // a name of the test's own, so it never meets a window the owner started with --control
    let name = format!("test-bridge-{}", std::process::id());
    let pipe_path = h.state_mut().listen(Some(&name)).unwrap();
    #[cfg(windows)]
    assert_eq!(pipe_path, format!(r"\\.\pipe\mp4splitnjoin-{name}"));
    #[cfg(target_os = "linux")]
    assert_eq!(pipe_path, format!("{}/mp4splitnjoin-{name}.sock", std::env::var("XDG_RUNTIME_DIR").unwrap()));
    let beside = std::env::current_exe().unwrap().with_file_name("mp4splitnjoin-control.json");
    assert!(!beside.exists(), "nothing written beside the program to say where the window is");
    let second = h.state_mut().listen(Some(&name)).unwrap_err();
    assert!(second.contains("another window already listens"), "one window at a time: {second}");

    // only this account may open the pipe, and a line without the protocol's token closes it
    {
        #[cfg(windows)]
        let probe = {
            let probe = std::fs::OpenOptions::new().read(true).write(true).open(&pipe_path).unwrap();
            let acl = pipe::access_of(&probe).unwrap();
            let sid = pipe::user_sid().unwrap();
            assert!(acl.starts_with("D:P") && acl.matches("(A;").count() == 1 && acl.contains(&sid), "{acl}");
            probe
        };
        // the socket is the owner's alone, in a folder only this account can open, and the window
        // sees this account at the other end
        #[cfg(target_os = "linux")]
        let probe = {
            use std::os::unix::fs::MetadataExt;
            let m = std::fs::symlink_metadata(&pipe_path).unwrap();
            assert_eq!((m.mode() & 0o777, m.uid()), (0o600, pipe::uid()));
            pipe::runtime_folder(std::env::var_os("XDG_RUNTIME_DIR"), pipe::uid()).unwrap();
            let probe = std::os::unix::net::UnixStream::connect(&pipe_path).unwrap();
            assert_eq!(pipe::peer_uid(&probe), Some(pipe::uid()));
            probe
        };
        writeln!(&probe, "{}", json!({"id": 1, "token": "f".repeat(64), "method": "doc", "params": {}})).unwrap();
        let mut reader = BufReader::new(&probe);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["ok"], false);
        assert!(reply["error"].as_str().unwrap().contains("authentication failed"), "{reply}");
        line.clear();
        assert_eq!(reader.read_line(&mut line).unwrap_or(0), 0, "the connection stayed open: {line}");
    }

    let mut s = Session::start(&["--mcp", "--bridge", "--pipe", &name]);
    let tools = s.request_with("tools/list", json!({"_meta": meta()}), &mut pump(&mut h));
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), 14, "{names:?}");
    assert!(names.contains(&"ui_click") && names.contains(&"ui_screenshot"));

    assert_eq!(s.run_with("file.open", json!({"path": src}), &mut pump(&mut h))["video"], 1);
    common::until(&mut h, "the picture", App::has_picture);
    s.run_with("cut.exact", json!({}), &mut pump(&mut h));
    s.run_with("play.seek", json!({"at": 3}), &mut pump(&mut h));
    let els = s.call_with("ui_elements", json!({}), &mut pump(&mut h));
    let ids: Vec<String> = els["structuredContent"]["elements"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap().to_owned()).collect();
    for id in ["file.open", "tabs.V1", "tabs.V1.close", "split.here", "cut.exact", "cut.keyframe", "play.toggle", "play.back", "time", "timeline.overview", "timeline.detail", "mode.join", "export", "menu.more"] {
        assert!(ids.iter().any(|i| i == id), "{id} is not among {ids:?}");
    }

    // the agent clicks Split here and presses K, as the owner would
    let r = s.call_with("ui_click", json!({"id": "split.here"}), &mut pump(&mut h));
    assert!(r["isError"].is_null(), "{r}");
    assert_eq!(h.state().parts().len(), 2);
    s.call_with("ui_key", json!({"key": "K"}), &mut pump(&mut h));
    assert!(!h.state().parts()[1].kept);
    let unknown = s.call_with("ui_click", json!({"id": "nope"}), &mut pump(&mut h));
    assert_eq!(unknown["isError"], true);
    // a time typed into the time field
    s.call_with("ui_click", json!({"id": "time"}), &mut pump(&mut h));
    s.call_with("ui_key", json!({"key": "Ctrl+A"}), &mut pump(&mut h));
    s.call_with("ui_type", json!({"text": "0:05.000"}), &mut pump(&mut h));
    s.call_with("ui_key", json!({"key": "Enter"}), &mut pump(&mut h));
    assert!((h.state().position().seconds() - 5.0).abs() < 1e-6, "{}", h.state().position().seconds());

    // Join mode, and V1-P1 added from Join Parts
    s.call_with("ui_click", json!({"id": "mode.join"}), &mut pump(&mut h));
    for _ in 0..30 {
        pump(&mut h)();
    }
    let ui = s.call_with("ui_inspect", json!({}), &mut pump(&mut h));
    assert_eq!(ui["structuredContent"]["mode"], "join", "{ui}");
    // V1-P2 was skipped with K: its button in Add parts is grey and refuses the click
    let refused = s.call_with("ui_click", json!({"id": "join.add.V1-P2"}), &mut pump(&mut h));
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(Session::text(&refused).contains("skipped in Split Parts"), "{refused}");
    assert!(h.state().joined().is_empty());
    // kept again (the command shows Split mode), and back to Join mode
    s.run_with("split.keep", json!({"video": 1, "part": 2}), &mut pump(&mut h));
    s.call_with("ui_click", json!({"id": "mode.join"}), &mut pump(&mut h));
    for _ in 0..30 {
        pump(&mut h)();
    }
    for add in ["join.add.V1-P1", "join.add.V1-P2"] {
        let r = s.call_with("ui_click", json!({"id": add}), &mut pump(&mut h));
        assert!(r["isError"].is_null(), "{r}");
    }
    assert_eq!(h.state().joined(), [(1, 1), (1, 2)]);
    // the second part dragged along the timeline in front of the first
    pump(&mut h)();
    let r = s.call_with("ui_drag", json!({"from": "join.block.2", "to": "join.block.1"}), &mut pump(&mut h));
    assert!(r["isError"].is_null(), "{r}");
    assert_eq!(h.state().joined(), [(1, 2), (1, 1)]);

    // the window as the agent sees it
    let shot = s.call_with("ui_screenshot", json!({}), &mut pump(&mut h));
    assert_eq!(shot["content"][0]["mimeType"], "image/jpeg", "{shot}");
    let bytes = unbase64(shot["content"][0]["data"].as_str().unwrap());
    let img = image::load_from_memory(&bytes).unwrap();
    assert_eq!((img.width(), img.height()), (1280, 800));
    std::fs::write(folder.join("window.jpg"), &bytes).unwrap();

    // an export through the bridge, waited for
    let joined = folder.join("joined.mp4");
    let done = s.run_with("export.join", json!({"path": joined}), &mut pump(&mut h));
    assert_eq!(done["wrote"], json!([joined]));
    assert_eq!(mp4splitnjoin::player::Movie::open(&joined).unwrap().timeline.frames.len(), 720);

    assert!(s.close().success());
    h.state_mut().stop_listening();
    #[cfg(target_os = "linux")]
    assert!(!std::path::Path::new(&pipe_path).exists(), "the window's socket is deleted when it stops answering");
    assert!(!beside.exists(), "and nothing written by the end");
}
