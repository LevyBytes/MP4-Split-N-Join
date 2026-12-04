//! An MCP client as an agent is one: it starts the program with `--mcp` as a child process (no
//! window) and speaks JSON-RPC lines over its standard input and output. The window tests use it
//! too (`bridge/`), not all of it.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub const EXE: &str = env!("CARGO_BIN_EXE_mp4splitnjoin");
pub const MODERN: &str = "2026-07-28";

/// Child processes start without a window.
pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// The `_meta` every `2026-07-28` request carries.
pub fn meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "tests", "version": "1"},
    })
}

/// Standard base64 (RFC 4648), as MCP images carry it.
pub fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let bytes: Vec<u8> = text.bytes().filter(|&c| c != b'=').collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &c)| n | (u32::from(value(c)) << (18 - 6 * i)));
        out.extend(n.to_be_bytes()[1..chunk.len()].iter().copied());
    }
    out
}

pub struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Value>,
    next: u64,
    /// Notifications the server sent (progress).
    pub notes: Vec<Value>,
}

impl Session {
    pub fn start(args: &[&str]) -> Session {
        let mut child = hidden(Command::new(EXE).args(args)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let out = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let v = serde_json::from_str(&line).unwrap_or_else(|_| json!({"not_json": line}));
                if tx.send(v).is_err() {
                    break;
                }
            }
        });
        Session { stdin: child.stdin.take(), child, lines: rx, next: 1, notes: Vec::new() }
    }

    /// One line as it is.
    pub fn raw(&mut self, text: &str) {
        let s = self.stdin.as_mut().unwrap();
        // one write, so lines sent together arrive together
        s.write_all(format!("{text}\n").as_bytes()).unwrap();
        s.flush().unwrap();
    }

    /// The next line the server writes, if one comes within `wait`.
    pub fn next_line(&mut self, wait: Duration) -> Option<Value> {
        self.lines.recv_timeout(wait).ok()
    }

    /// A new request id.
    pub fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// The reply to request `id`; `pump` runs while waiting (the bridge test draws its window).
    pub fn wait_for(&mut self, id: u64, pump: &mut dyn FnMut()) -> Value {
        let start = Instant::now();
        loop {
            assert!(start.elapsed() < Duration::from_secs(120), "no reply to request {id}");
            pump();
            match self.lines.recv_timeout(Duration::from_millis(2)) {
                Ok(v) if v["id"] == id => return v,
                Ok(v) => self.notes.push(v),
                Err(_) => {}
            }
        }
    }

    pub fn request_with(&mut self, method: &str, params: Value, pump: &mut dyn FnMut()) -> Value {
        let id = self.id();
        self.raw(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string());
        self.wait_for(id, pump)
    }

    pub fn request(&mut self, method: &str, params: Value) -> Value {
        self.request_with(method, params, &mut || {})
    }

    /// A `2026-07-28` request.
    pub fn modern(&mut self, method: &str, mut params: Value) -> Value {
        let mut m = meta();
        if let Some(t) = params.get("_meta").and_then(|x| x.get("progressToken")).cloned() {
            m["progressToken"] = t;
        }
        params["_meta"] = m;
        self.request(method, params)
    }

    /// The result of tool `name` (`2026-07-28`).
    pub fn call_with(&mut self, name: &str, args: Value, pump: &mut dyn FnMut()) -> Value {
        let r = self.request_with("tools/call", json!({"name": name, "arguments": args, "_meta": meta()}), pump);
        assert!(r["error"].is_null(), "{name}: {r}");
        assert_eq!(r["result"]["resultType"], "complete", "{name}: {r}");
        r["result"].clone()
    }

    pub fn call(&mut self, name: &str, args: Value) -> Value {
        self.call_with(name, args, &mut || {})
    }

    /// Command `id` run with `args`; it must not fail. What it did.
    pub fn run_with(&mut self, id: &str, args: Value, pump: &mut dyn FnMut()) -> Value {
        let r = self.call_with("command_run", json!({"id": id, "args": args}), pump);
        assert!(r["isError"].is_null(), "{id}: {r}");
        r["structuredContent"].clone()
    }

    pub fn run(&mut self, id: &str, args: Value) -> Value {
        self.run_with(id, args, &mut || {})
    }

    /// The text of a tool result.
    pub fn text(result: &Value) -> String {
        result["content"][0]["text"].as_str().unwrap_or_default().to_owned()
    }

    /// Close the program's input; it must end by itself.
    pub fn close(mut self) -> ExitStatus {
        drop(self.stdin.take());
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "the program did not end when its input closed");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // a test that failed half way leaves no program running
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
