//! The terminal: `mp4splitnjoin commands`, `describe <id>`, `inspect <file>` and
//! `exec <id> key=value … [<id> key=value …]` print JSON, so a script does what an agent does,
//! without a window. The program attaches to the terminal it was started from. Exit status: 0 when
//! everything ran, 1 when a command failed, 2 when the words were wrong.

use std::io::Write;

use serde_json::{Value, json};

use crate::app::{App, Decoding};
use crate::commands::{Command, SPECS};
use crate::mcp::{Host, Local, run_command};
use crate::settings::Settings;

pub const WORDS: &[&str] = &["commands", "describe", "inspect", "exec", "help", "--help", "-h"];

const HELP: &str = "MP4 Split N Join

  mp4splitnjoin [video.mp4] [--control [--pipe <name>]]
      The window. With --control it also answers agents through the bridge, on a pipe (Windows)
      or socket (Linux) named for your account (--pipe gives a second window its own).
  mp4splitnjoin --mcp [--bridge [--pipe <name>]]
      The MCP server on standard input and output, without a window; with --bridge it works the
      window started with --control instead.
  mp4splitnjoin commands
      Every command as JSON: id, title, keys, arguments.
  mp4splitnjoin describe <id>
      One command.
  mp4splitnjoin inspect <file>
      A video's facts.
  mp4splitnjoin exec <id> [key=value ...] [<id> [key=value ...] ...]
      Runs commands in order without a window, as the buttons do, and prints what each did.
      Values are JSON when they read as JSON (12.5, true), text otherwise; paths are absolute.
      Example: exec file.open path=D:\\v.mp4 split.here at=12.5 export.split folder=D:\\out
";

/// The program has no console of its own (it is a window program): write to the terminal that
/// started it, unless its output already goes somewhere (a pipe, a file).
#[cfg(windows)]
fn attach() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> *mut core::ffi::c_void;
        fn AttachConsole(pid: u32) -> i32;
    }
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    // SAFETY: plain calls without pointers in.
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if out.is_null() || out as isize == -1 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(not(windows))]
fn attach() {}

fn print(v: &Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", serde_json::to_string_pretty(v).unwrap_or_default());
    let _ = out.flush();
}

fn fail(message: &str) -> i32 {
    eprintln!("mp4splitnjoin: {message}");
    2
}

/// `key=value` as a JSON pair: JSON when it reads as JSON, text otherwise.
fn pair(text: &str) -> Option<(String, Value)> {
    let (k, v) = text.split_once('=')?;
    Some((k.to_owned(), serde_json::from_str(v).unwrap_or_else(|_| json!(v))))
}

/// Run the terminal words in `args` (after the program's name); the exit status.
pub fn main(args: &[String], decoding: Decoding) -> i32 {
    attach();
    let word = args.first().map(String::as_str).unwrap_or("help");
    let app = || Local(App::headless(Settings::load(), decoding.clone()));
    match word {
        "commands" => {
            print(&app().call("commands", json!({})).unwrap_or_default());
            0
        }
        "describe" => match args.get(1) {
            Some(id) => match app().call("describe", json!({"id": id})) {
                Ok(v) => {
                    print(&v);
                    0
                }
                Err(e) => fail(&e),
            },
            None => fail("describe what? mp4splitnjoin describe split.here"),
        },
        "inspect" => match args.get(1) {
            Some(file) => {
                let path = std::path::absolute(file).unwrap_or_else(|_| file.into());
                match app().call("video", json!({"path": path})) {
                    Ok(v) => {
                        print(&v);
                        0
                    }
                    Err(e) => {
                        eprintln!("mp4splitnjoin: {e}");
                        1
                    }
                }
            }
            None => fail("inspect what? mp4splitnjoin inspect D:\\video.mp4"),
        },
        "exec" => {
            // split the words into commands: an id, then its key=value pairs
            let mut list: Vec<(String, serde_json::Map<String, Value>)> = Vec::new();
            for a in &args[1..] {
                match pair(a) {
                    Some((k, v)) => match list.last_mut() {
                        Some((_, m)) => {
                            m.insert(k, v);
                        }
                        None => return fail(&format!("`{a}` comes before any command")),
                    },
                    None if SPECS.iter().any(|s| s.id == a) => list.push((a.clone(), serde_json::Map::new())),
                    None => return fail(&format!("`{a}` is not a command (mp4splitnjoin commands lists them) nor key=value")),
                }
            }
            if list.is_empty() {
                return fail("exec what? mp4splitnjoin exec file.open path=D:\\v.mp4 split.here at=12.5");
            }
            for (id, args) in &list {
                if let Err(e) = Command::parse(id, &Value::Object(args.clone())) {
                    return fail(&e);
                }
            }
            let mut host = app();
            let mut results = Vec::new();
            let mut status = 0;
            for (id, args) in list {
                match run_command(&mut host, &id, Value::Object(args), &mut || false, &mut |_, _, _| {}) {
                    Ok(v) => results.push(json!({"id": id, "ok": true, "result": v})),
                    Err(e) => {
                        results.push(json!({"id": id, "ok": false, "error": e}));
                        status = 1;
                        break;
                    }
                }
            }
            print(&json!({"results": results}));
            status
        }
        _ => {
            let _ = std::io::stdout().lock().write_all(HELP.as_bytes());
            0
        }
    }
}
