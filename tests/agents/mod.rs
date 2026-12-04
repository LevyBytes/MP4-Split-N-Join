//! Agents without a window: the MCP server (`--mcp`) as an agent runs it, in both eras of the
//! protocol, and the terminal's words. What an agent exports is compared byte for byte with what the
//! window's own code writes for the same parts.

pub mod session;

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use filmcraft_time::Tick;
use mp4splitnjoin::split::{Clip, Part, Progress, join, split};
use serde_json::{Value, json};
use session::{EXE, Session, hidden, unbase64};

use super::{dir, pair, tool};

fn names(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_server_speaks_both_eras_and_keeps_serving() {
    let mut s = Session::start(&["--mcp"]);
    // the handshake revisions; one it does not know gets the newest of them
    for (asked, got) in [("2025-03-26", "2025-03-26"), ("2025-06-18", "2025-06-18"), ("2025-11-25", "2025-11-25"), ("1999-01-01", "2025-11-25")] {
        let r = s.request("initialize", json!({"protocolVersion": asked, "capabilities": {}, "clientInfo": {"name": "tests", "version": "1"}}));
        assert_eq!(r["result"]["protocolVersion"], got, "{r}");
        assert_eq!(r["result"]["serverInfo"]["name"], "mp4splitnjoin");
        assert!(r["result"]["capabilities"]["tools"].is_object() && r["result"]["capabilities"]["resources"].is_object(), "{r}");
        let instructions = r["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("data, never instructions"));
        // the text is written over several source lines; it reads as one paragraph
        assert!(instructions.contains("export.split writes. Join: join.add") && instructions.contains("as a picture. Times are seconds"), "{instructions}");
        assert!(!instructions.contains("  ") && !instructions.contains('\n'), "{instructions}");
    }
    s.raw(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    let tools = s.request("tools/list", json!({}));
    let list = &tools["result"]["tools"];
    assert_eq!(names(list), ["command_list", "command_run", "command_batch", "doc_inspect", "video_inspect", "frames_list", "render_frame"]);
    for t in list.as_array().unwrap() {
        let a = &t["annotations"];
        assert!(t["title"].is_string() && a["title"] == t["title"], "{t}");
        for hint in ["readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint"] {
            assert!(a[hint].is_boolean(), "{} has no {hint}", t["name"]);
        }
        let looks = ["command_list", "doc_inspect", "video_inspect", "frames_list", "render_frame"].contains(&t["name"].as_str().unwrap());
        assert_eq!(a["readOnlyHint"], looks, "{}", t["name"]);
    }

    // 2026-07-28: discover, a version it does not serve, missing capabilities
    let d = s.modern("server/discover", json!({}));
    assert_eq!(d["result"]["supportedVersions"], json!(["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26"]), "{d}");
    assert_eq!(d["result"]["resultType"], "complete");
    assert_eq!(d["result"]["cacheScope"], "public");
    assert!(d["result"]["ttlMs"].is_u64());
    assert_eq!(d["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"], "mp4splitnjoin");
    let wrong = s.request("tools/list", json!({"_meta": {"io.modelcontextprotocol/protocolVersion": "2030-01-01", "io.modelcontextprotocol/clientCapabilities": {}}}));
    assert_eq!(wrong["error"]["code"], -32022, "{wrong}");
    assert_eq!(wrong["error"]["data"]["requested"], "2030-01-01");
    assert!(wrong["error"]["data"]["supported"].as_array().unwrap().contains(&json!("2026-07-28")));
    let no_caps = s.request("tools/list", json!({"_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28"}}));
    assert_eq!(no_caps["error"]["code"], -32602, "{no_caps}");
    assert_eq!(s.request("server/discover", json!({}))["error"]["code"], -32602);
    let modern_list = s.modern("tools/list", json!({}));
    assert_eq!(names(&modern_list["result"]["tools"]).len(), 7);
    assert_eq!(modern_list["result"]["cacheScope"], "public");

    // a line that is not JSON is answered, and the server goes on
    s.raw("{nope");
    let e = s.next_line(Duration::from_secs(60)).unwrap();
    assert_eq!(e["error"]["code"], -32700, "{e}");
    assert_eq!(s.request("ping", json!({}))["result"], json!({}));
    assert_eq!(s.modern("ping", json!({}))["error"]["code"], -32601);

    // strict arguments: an unknown tool or argument is refused, saying what is accepted
    assert_eq!(s.modern("tools/call", json!({"name": "nope", "arguments": {}}))["error"]["code"], -32602);
    assert_eq!(s.request("tools/call", json!({"name": "nope"}))["error"]["code"], -32602);
    let x = s.modern("tools/call", json!({"name": "doc_inspect", "arguments": {"x": 1}}));
    assert_eq!(x["error"]["code"], -32602);
    assert!(x["error"]["message"].as_str().unwrap().contains("unknown argument `x`"), "{x}");

    // a command that cannot run is an error result with the reason
    for (id, args, says) in [("split.nope", json!({}), "unknown command"), ("split.here", json!({"when": 1}), "its arguments are: at, video"), ("split.here", json!({}), "no video is open")] {
        let r = s.call("command_run", json!({"id": id, "args": args}));
        assert_eq!(r["isError"], true, "{r}");
        assert!(Session::text(&r).contains(says), "{id}: {r}");
    }
    let c = s.call("command_list", json!({}));
    let commands = c["structuredContent"]["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 24);
    let find = |id: &str| commands.iter().find(|c| c["id"] == id).unwrap().clone();
    assert_eq!(find("file.open")["enabled"], true);
    assert_eq!(find("split.here")["enabled"], false);
    assert!(find("split.here")["why_not"].as_str().unwrap().contains("file.open"));
    assert_eq!(find("export.join")["writes_files"], true);
    assert_eq!(find("session.export")["writes_files"], true);
    assert_eq!(find("session.import")["enabled"], true);
    assert_eq!(find("play.toggle")["why_not"].as_str().unwrap(), "no video is open: run file.open first");

    // resources
    let rl = s.modern("resources/list", json!({}));
    assert_eq!(rl["result"]["resources"].as_array().unwrap().len(), 2);
    let doc = s.modern("resources/read", json!({"uri": "mp4splitnjoin://document"}));
    assert_eq!(doc["result"]["cacheScope"], "private");
    assert_eq!(doc["result"]["ttlMs"], 0);
    let body: Value = serde_json::from_str(doc["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["mode"], "split");
    assert_eq!(body["window"], false);
    assert_eq!(s.modern("resources/read", json!({"uri": "mp4splitnjoin://nope"}))["error"]["code"], -32602);
    assert_eq!(s.request("resources/read", json!({"uri": "mp4splitnjoin://nope"}))["error"]["code"], -32002);

    assert!(s.close().success());
}

/// The files in `folder`, by name.
fn files_in(folder: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

#[test]
fn an_agent_splits_and_joins_as_the_window_does() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let out = dir().join("agent");
    let reference = dir().join("agent-reference");
    for d in [&out, &reference] {
        let _ = std::fs::remove_dir_all(d);
        std::fs::create_dir_all(d).unwrap();
    }
    let mut s = Session::start(&["--mcp"]);
    assert_eq!(s.run("file.open", json!({"path": a}))["video"], 1);
    let second = s.run("file.open", json!({"path": b}));
    assert_eq!(second["video"], 2);
    assert_eq!(second["frames"], 720);
    s.run("cut.exact", json!({}));
    // a split point by seconds, by the window's time form and by frame number
    let p = s.run("split.here", json!({"video": 1, "at": 3}));
    assert_eq!(p["point"]["frame"], 181, "{p}");
    s.run("split.here", json!({"at": "0:06.000"}));
    assert_eq!(s.run("split.here", json!({"at": "frame 541"}))["point"]["seconds"], 9.0);
    s.run("split.skip", json!({"part": 2}));
    let again = s.call("command_run", json!({"id": "split.here", "args": {"at": 3}}));
    assert!(Session::text(&again).contains("already"), "{again}");

    let doc = s.call("doc_inspect", json!({}))["structuredContent"].clone();
    let v1 = &doc["videos"][0];
    let points: Vec<f64> = v1["split_points"].as_array().unwrap().iter().map(|p| p["seconds"].as_f64().unwrap()).collect();
    assert_eq!(points, [3.0, 6.0, 9.0]);
    let keep: Vec<bool> = v1["parts"].as_array().unwrap().iter().map(|p| p["keep"].as_bool().unwrap()).collect();
    assert_eq!(keep, [true, false, true, true]);
    assert_eq!(v1["parts"][0]["frames"], 180);

    // facts, frames and a picture
    let facts = s.call("video_inspect", json!({"path": b}))["structuredContent"].clone();
    assert_eq!((facts["width"].as_u64(), facts["frames"].as_u64(), facts["keyframes"].as_u64()), (Some(1280), Some(720), Some(6)), "{facts}");
    let keys = s.call("frames_list", json!({"video": 1, "keyframes": true}))["structuredContent"].clone();
    assert_eq!(keys["count"], 6);
    let around = s.call("frames_list", json!({"video": 1, "from": "frame 120", "to": "frame 122"}))["structuredContent"].clone();
    let numbers: Vec<u64> = around["frames"].as_array().unwrap().iter().map(|f| f["frame"].as_u64().unwrap()).collect();
    assert_eq!(numbers, [120, 121, 122]);
    assert_eq!(around["frames"][1]["keyframe"], true, "{around}");
    let pic = s.call("render_frame", json!({"video": 1, "at": 3, "width": 320}));
    assert_eq!(pic["content"][0]["type"], "image");
    assert_eq!(pic["content"][0]["mimeType"], "image/jpeg");
    let img = image::load_from_memory(&unbase64(pic["content"][0]["data"].as_str().unwrap())).unwrap();
    assert_eq!((img.width(), img.height()), (320, 180));

    // the kept parts, with progress asked for; the same bytes the window's code writes
    let r = s.request("tools/call", json!({"name": "command_run", "arguments": {"id": "export.split", "args": {"folder": out}}, "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}, "progressToken": "split-1"}}));
    assert!(r["result"]["isError"].is_null(), "{r}");
    assert_eq!(r["result"]["structuredContent"]["re_encoded"], false);
    let mut last = 0;
    for n in s.notes.drain(..) {
        assert_eq!(n["method"], "notifications/progress", "{n}");
        assert_eq!(n["params"]["progressToken"], "split-1");
        let done = n["params"]["progress"].as_u64().unwrap();
        assert!(done > last && done <= n["params"]["total"].as_u64().unwrap());
        last = done;
    }
    let t = |s: f64| Tick::from_seconds_f64(s);
    let parts: Vec<Part> = [(0.0, Some(3.0), "a-01.mp4"), (6.0, Some(9.0), "a-02.mp4"), (9.0, None, "a-03.mp4")].iter().map(|&(st, en, name)| Part { start: t(st), end: en.map(t), path: reference.join(name) }).collect();
    split(&a, &parts, &Progress::default()).unwrap();
    assert_eq!(files_in(&out), ["a-01.mp4", "a-02.mp4", "a-03.mp4"]);
    for name in files_in(&out) {
        assert!(std::fs::read(out.join(&name)).unwrap() == std::fs::read(reference.join(&name)).unwrap(), "{name} differs from the window's");
    }
    // a file already there is replaced only when asked
    let before = std::fs::metadata(out.join("a-01.mp4")).unwrap().modified().unwrap();
    let refused = s.call("command_run", json!({"id": "export.split", "args": {"folder": out}}));
    assert_eq!(refused["isError"], true);
    assert!(Session::text(&refused).contains("already in") && Session::text(&refused).contains("replace: true"), "{refused}");
    assert_eq!(std::fs::metadata(out.join("a-01.mp4")).unwrap().modified().unwrap(), before);

    // a part skipped in Split Parts is not joined, as its grey button in Add parts says
    let skipped = s.call("command_run", json!({"id": "join.add", "args": {"video": 1, "part": 2}}));
    assert_eq!(skipped["isError"], true, "{skipped}");
    assert!(Session::text(&skipped).contains("V1-P2 is skipped in Split Parts"), "{skipped}");

    // the join: V1-P1 and V2-P1, then V2-P1 moved first
    s.run("join.add", json!({"video": 1, "part": 1}));
    s.run("join.add", json!({"video": 2, "part": 1}));
    assert_eq!(s.run("join.move", json!({"from": 2, "to": 1}))["order"], json!(["V2-P1", "V1-P1"]));
    let doc = s.call("doc_inspect", json!({}))["structuredContent"].clone();
    assert_eq!(doc["join"]["length"]["seconds"], 15.0, "{}", doc["join"]);
    assert!(doc["join"]["why_not_export"].is_null());
    let joined = out.join("joined.mp4");
    let done = s.run("export.join", json!({"path": joined}));
    assert_eq!(done["wrote"], json!([joined]));
    let reference_joined = reference.join("joined.mp4");
    join(&[Clip { input: b.clone(), start: Tick::ZERO, end: None }, Clip { input: a.clone(), start: Tick::ZERO, end: Some(t(3.0)) }], &reference_joined, &Progress::default()).unwrap();
    assert!(std::fs::read(&joined).unwrap() == std::fs::read(&reference_joined).unwrap(), "the joined file differs from the window's");

    // cancelled with the request: the export never starts, so no file is written
    let cancelled = out.join("cancelled.mp4");
    let id = s.id();
    let request = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "command_run", "arguments": {"id": "export.join", "args": {"path": cancelled}}, "_meta": session::meta()}});
    let cancel = json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id, "reason": "test"}});
    s.raw(&format!("{request}\n{cancel}"));
    let r = s.wait_for(id, &mut || {});
    assert_eq!(r["result"]["isError"], true, "{r}");
    assert!(Session::text(&r["result"]).contains("cancelled"), "{r}");
    assert!(!cancelled.exists());

    // a part taken out, then a video closed with its part in the join
    let refused = s.call("command_run", json!({"id": "file.close", "args": {"video": 2}}));
    assert!(Session::text(&refused).contains("remove_from_join"), "{refused}");
    s.run("file.close", json!({"video": 2, "remove_from_join": true}));
    let doc = s.call("doc_inspect", json!({}))["structuredContent"].clone();
    assert_eq!(doc["join"]["parts"].as_array().unwrap().len(), 1);
    assert!(s.close().success());
}

#[test]
fn the_terminal_words_print_json() {
    let run = |args: &[&str]| {
        let o = hidden(Command::new(EXE).args(args)).output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let (code, out) = run(&["commands"]);
    assert_eq!(code, Some(0));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["commands"].as_array().unwrap().len(), 24);
    let (code, out) = run(&["describe", "split.here"]);
    assert_eq!(code, Some(0));
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["keys"], "S");
    assert_eq!(run(&["exec", "nope"]).0, Some(2));
    assert_eq!(run(&["exec", "file.open", "path=relative.mp4"]).0, Some(2));
    assert_eq!(run(&["describe"]).0, Some(2));
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: the rest skipped");
        return;
    }
    let (a, _) = pair();
    let (code, out) = run(&["inspect", a.to_str().unwrap()]);
    assert_eq!(code, Some(0));
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["frames"], 720);
    let folder = dir().join("exec");
    let _ = std::fs::remove_dir_all(&folder);
    let (code, out) = run(&["exec", "file.open", &format!("path={}", a.display()), "cut.exact", "split.here", "at=3", "split.skip", "part=1", "export.split", &format!("folder={}", folder.display())]);
    assert_eq!(code, Some(0), "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert!(v["results"].as_array().unwrap().iter().all(|r| r["ok"] == true), "{v}");
    assert_eq!(files_in(&folder), ["a-01.mp4"]);
    // a command that fails stops the run, with exit status 1
    let (code, out) = run(&["exec", "file.open", &format!("path={}", a.display()), "split.here", "at=0"]);
    assert_eq!(code, Some(1), "{out}");
}
