//! The bridge's channel, made only for a window started with `--control`: on Windows a named pipe
//! only this Windows account may open (`pipe/windows.rs`), on Linux a socket only this account may
//! open (`pipe/linux.rs`). Its name is fixed for the account, so the bridge finds it without any
//! file, and one window at a time can have it (`--pipe <name>` gives a window, and the bridge,
//! another). The lines are craft-libs' control protocol: JSON of at most 4 MiB, the connection
//! closed at the first line that is not a request. At most four connections at once; one idle for
//! two minutes is closed.

use std::io::{BufReader, Write};
use std::time::{Duration, Instant};

use serde_json::Value;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "linux")]
pub use linux::{listen, peer_uid, runtime_folder, uid};
#[cfg(not(any(windows, target_os = "linux")))]
use other as os;
#[cfg(not(any(windows, target_os = "linux")))]
pub use other::listen;
#[cfg(windows)]
use windows as os;
#[cfg(windows)]
pub use windows::{access_of, listen, user_sid};

/// The longest request or reply line.
pub const MAX_LINE: usize = 4 << 20;
/// Connections at once.
pub const MAX_CONNECTIONS: u32 = 4;
/// A connection with nothing to do for this long is closed; a reply the window owes for this long
/// is given up.
pub const IDLE: Duration = Duration::from_secs(120);

/// craft-libs' protocol carries a session token on every line. With no file to hand one over,
/// both ends use this fixed value; it is not a secret. What keeps others out is the channel's
/// access (this account only) and, on Windows, its refusal of other computers.
pub const PROTOCOL_TOKEN: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The channel of a window started with `--control`: one name for this account (and, on Windows,
/// its session), or, with `name` (from `--pipe`), `\\.\pipe\mp4splitnjoin-<name>` on Windows and
/// `$XDG_RUNTIME_DIR/mp4splitnjoin-<name>.sock` on Linux.
pub fn pipe_name(name: Option<&str>) -> Result<String, String> {
    match name {
        Some(n) if !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') => os::place(n),
        Some(n) => Err(format!("`{n}` is not a pipe name: use at most 64 letters, digits, - and _")),
        None => os::account_pipe(),
    }
}

/// The window stops answering on `pipe`: on Linux its socket file is deleted when it is still
/// this program's; a Windows pipe goes when the program ends.
pub fn forget(pipe: &str) {
    os::forget(pipe);
}

/// Elsewhere there is no bridge.
#[cfg(not(any(windows, target_os = "linux")))]
mod other {
    use serde_json::Value;

    pub(super) type Stream = std::fs::File;
    const NONE: &str = "the bridge is made for Windows and Linux";

    pub(super) fn place(_name: &str) -> Result<String, String> {
        Err(NONE.into())
    }
    pub(super) fn account_pipe() -> Result<String, String> {
        Err(NONE.into())
    }
    pub(super) fn open(_pipe: &str) -> std::io::Result<Stream> {
        Err(std::io::Error::other(NONE))
    }
    pub(super) fn busy(_e: &std::io::Error) -> bool {
        false
    }
    pub(super) fn forget(_pipe: &str) {}
    pub fn listen(_pipe: &str, _handle: impl Fn(String, Value) -> Option<Value> + Clone + Send + 'static) -> Result<(), String> {
        Err(NONE.into())
    }
}

/// An agent's side of the channel: requests to the window, one at a time.
pub struct Client {
    pipe: String,
    conn: Option<(os::Stream, BufReader<os::Stream>)>,
    next: u64,
}

impl Client {
    /// A client of the channel `pipe` (see [`pipe_name`]).
    pub fn new(pipe: String) -> Client {
        Client { pipe, conn: None, next: 1 }
    }

    /// The last call kept its connection (a failed one drops it).
    pub fn connected(&self) -> bool {
        self.conn.is_some()
    }

    fn connect(&self) -> Result<(os::Stream, BufReader<os::Stream>), String> {
        let started = Instant::now();
        loop {
            match os::open(&self.pipe) {
                Ok(s) => {
                    let reader = BufReader::new(s.try_clone().map_err(|e| e.to_string())?);
                    return Ok((s, reader));
                }
                // every connection taken: wait a little for one
                Err(e) if os::busy(&e) && started.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(100)),
                // no pipe, or a socket nobody answers on
                Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused) => return Err("no window is listening: start MP4 Split N Join with --control".into()),
                Err(e) => return Err(format!("cannot reach the window: {e}")),
            }
        }
    }

    /// Send `line` and read the reply; the error says whether the request went out.
    fn send(&mut self, line: &str) -> Result<Value, (bool, String)> {
        if self.conn.is_none() {
            self.conn = Some(self.connect().map_err(|e| (false, e))?);
        }
        let Some((stream, reader)) = &mut self.conn else { return Err((false, "not connected".into())) };
        stream.write_all(line.as_bytes()).and_then(|()| stream.flush()).map_err(|e| (false, e.to_string()))?;
        let mut buf = Vec::new();
        match craft_control_protocol::read_bounded_line(reader, &mut buf, MAX_LINE) {
            Ok(true) => serde_json::from_slice(&buf).map_err(|e| (true, format!("the window's reply is not JSON: {e}"))),
            Ok(false) => Err((true, "the window closed the connection".into())),
            Err(e) => Err((true, format!("the window's reply could not be read: {e:?}"))),
        }
    }

    /// Ask the window `method`. A connection the window closed while idle is made again once, but
    /// only when the request never went out, so nothing runs twice.
    pub fn call(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        let id = self.next;
        self.next += 1;
        let line = craft_control_protocol::request_line(id, Some(PROTOCOL_TOKEN), method, params);
        let reply = match self.send(&line) {
            Ok(r) => r,
            Err((false, _)) if self.conn.is_some() => {
                self.conn = None;
                self.send(&line).map_err(|(_, e)| {
                    self.conn = None;
                    e
                })?
            }
            Err((_, e)) => {
                self.conn = None;
                return Err(e);
            }
        };
        craft_control_protocol::reply_result(&reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pipe_name_is_a_short_word() {
        let long = "x".repeat(65);
        for bad in ["", "a b", r"..\x", "../x", long.as_str()] {
            assert!(pipe_name(Some(bad)).unwrap_err().contains("is not a pipe name"), "{bad}");
        }
        assert!(craft_control_protocol::valid_token(PROTOCOL_TOKEN), "the protocol takes it");
    }
}
