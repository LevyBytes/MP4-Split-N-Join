//! The bridge's channel on Linux: a socket file in `$XDG_RUNTIME_DIR`, the session folder only this
//! account can open, named for the account (`mp4splitnjoin-<uid>.sock`) or by `--pipe`. Only this
//! account can open it: its folder's permissions and its own (the owner's alone), and each
//! connecting process's account, checked before a line is read. With no such folder the bridge
//! refuses to start rather than put its socket where others could reach it. A socket a window left
//! when it crashed is replaced; one a window still answers on is not.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;

use super::{IDLE, MAX_CONNECTIONS, MAX_LINE, PROTOCOL_TOKEN};

/// An agent's end of the socket.
pub(super) type Stream = UnixStream;

/// The longest path a socket can have (`sun_path`, with its NUL).
const SOCKET_PATH: usize = 108;

mod sys {
    use core::ffi::c_void;

    /// `struct ucred`.
    #[repr(C)]
    pub struct UCred {
        pub pid: i32,
        pub uid: u32,
        pub gid: u32,
    }

    // Linux's values, the same on x86-64 and ARM
    pub const SOL_SOCKET: i32 = 1;
    pub const SO_PEERCRED: i32 = 17;

    unsafe extern "C" {
        pub fn getuid() -> u32;
        pub fn getsockopt(fd: i32, level: i32, name: i32, value: *mut c_void, len: *mut u32) -> i32;
    }
}

/// This account's user id.
pub fn uid() -> u32 {
    // SAFETY: getuid takes nothing and cannot fail.
    unsafe { sys::getuid() }
}

/// The account of the process at the other end of `stream`, as the kernel recorded it when that
/// process connected.
pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let mut cred = sys::UCred { pid: 0, uid: u32::MAX, gid: u32::MAX };
    let mut len = size_of::<sys::UCred>() as u32;
    // SAFETY: an open socket, and room for one ucred, whose size is passed.
    let ok = unsafe { sys::getsockopt(stream.as_raw_fd(), sys::SOL_SOCKET, sys::SO_PEERCRED, (&raw mut cred).cast(), &mut len) } == 0;
    (ok && len as usize == size_of::<sys::UCred>()).then_some(cred.uid)
}

/// `var` (`$XDG_RUNTIME_DIR`) when it names a folder only account `uid` can open: its own, with no
/// permission for its group or anyone else.
pub fn runtime_folder(var: Option<OsString>, uid: u32) -> Result<PathBuf, String> {
    let dir = PathBuf::from(var.filter(|v| !v.is_empty()).ok_or("the bridge needs $XDG_RUNTIME_DIR, a folder only this account can open, and it is not set")?);
    let private = std::fs::metadata(&dir).is_ok_and(|m| m.is_dir() && m.uid() == uid && m.mode() & 0o077 == 0);
    if !dir.is_absolute() || !private {
        return Err(format!("$XDG_RUNTIME_DIR ({}) is not a folder only this account can open: the bridge does not put its socket where others could reach it", dir.display()));
    }
    Ok(dir)
}

/// The socket `file` in this account's runtime folder.
fn socket(file: &str) -> Result<String, String> {
    let dir = runtime_folder(std::env::var_os("XDG_RUNTIME_DIR"), uid())?;
    let path = dir.join(file).into_os_string().into_string().map_err(|_| "$XDG_RUNTIME_DIR is not UTF-8 text".to_owned())?;
    if path.len() >= SOCKET_PATH {
        return Err(format!("{path} is longer than a socket's path can be ({} bytes)", SOCKET_PATH - 1));
    }
    Ok(path)
}

/// The socket `--pipe <name>` names.
pub(super) fn place(name: &str) -> Result<String, String> {
    socket(&format!("mp4splitnjoin-{name}.sock"))
}

/// The socket for this account.
pub(super) fn account_pipe() -> Result<String, String> {
    socket(&format!("mp4splitnjoin-{}.sock", uid()))
}

/// Connect to the window's socket `pipe`.
pub(super) fn open(pipe: &str) -> std::io::Result<Stream> {
    UnixStream::connect(pipe)
}

/// A socket keeps waiting connections in its queue; none is refused as busy.
pub(super) fn busy(_e: &std::io::Error) -> bool {
    false
}

/// The sockets this program made: path, device and inode, so only its own file is ever deleted.
static MADE: Mutex<Vec<(String, u64, u64)>> = Mutex::new(Vec::new());

/// Delete the socket file `pipe` if it is still the one this program made (the window stops
/// answering the bridge).
pub(super) fn forget(pipe: &str) {
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(i) = made.iter().position(|m| m.0 == pipe) {
        let (_, dev, ino) = made.remove(i);
        if std::fs::symlink_metadata(pipe).is_ok_and(|m| m.dev() == dev && m.ino() == ino) {
            let _ = std::fs::remove_file(pipe);
        }
    }
}

/// The window's side: makes the socket `pipe` (see [`super::pipe_name`]) and answers each request
/// with `handle` (`None` once the window is gone), on threads of its own. Refused when another
/// window answers on that socket.
pub fn listen(pipe: &str, handle: impl Fn(String, Value) -> Option<Value> + Clone + Send + 'static) -> Result<(), String> {
    let path = Path::new(pipe);
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_socket() => {
            if UnixStream::connect(path).is_ok() {
                return Err(format!("another window already listens on {pipe}: one window at a time is started with --control (another can have its own with --pipe <name>)"));
            }
            // a window that ended without deleting it (it crashed): nobody answers on it
            std::fs::remove_file(path).map_err(|e| format!("cannot replace {pipe}: {e}"))?;
        }
        Ok(_) => return Err(format!("{pipe} is there and is not a socket; it is left as it is")),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{pipe}: {e}")),
    }
    let listener = UnixListener::bind(path).map_err(|e| format!("cannot make the socket {pipe}: {e}"))?;
    // the owner's alone, whatever the umask
    let made = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).and_then(|()| std::fs::symlink_metadata(path));
    let m = made.map_err(|e| {
        let _ = std::fs::remove_file(path);
        format!("cannot make the socket {pipe} this account's alone: {e}")
    })?;
    MADE.lock().unwrap_or_else(PoisonError::into_inner).push((pipe.to_owned(), m.dev(), m.ino()));
    let own = uid();
    let active = Arc::new(AtomicU32::new(0));
    std::thread::Builder::new()
        .name("control".into())
        .spawn(move || {
            loop {
                // four connections already: the next waits in the socket's queue until one ends
                while active.load(Ordering::Acquire) >= MAX_CONNECTIONS {
                    std::thread::sleep(Duration::from_millis(200));
                }
                let stream = match listener.accept() {
                    Ok((s, _)) => s,
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(100));
                        continue;
                    }
                };
                // another account's process is closed on before a line is read
                if peer_uid(&stream) != Some(own) {
                    continue;
                }
                active.fetch_add(1, Ordering::AcqRel);
                let (handle, done) = (handle.clone(), active.clone());
                let spawned = std::thread::Builder::new().name("control connection".into()).spawn(move || {
                    serve(&stream, handle);
                    done.fetch_sub(1, Ordering::AcqRel);
                });
                if spawned.is_err() {
                    active.fetch_sub(1, Ordering::AcqRel);
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// One connection: requests until it ends, sends something that is not a request, or waits on a
/// read or write for [`IDLE`].
fn serve(stream: &UnixStream, handle: impl Fn(String, Value) -> Option<Value>) {
    let _ = stream.set_read_timeout(Some(IDLE));
    let _ = stream.set_write_timeout(Some(IDLE));
    craft_control_protocol::serve_lines(stream, stream, PROTOCOL_TOKEN, MAX_LINE, handle);
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};

    use serde_json::json;

    use super::*;

    /// A folder only this account can open, under build/ (git ignored).
    fn private(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("build").join("tmp").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        dir
    }

    #[test]
    fn the_socket_goes_only_in_a_folder_this_account_alone_can_open() {
        let dir = private("pipe-folder");
        assert_eq!(runtime_folder(Some(dir.clone().into()), uid()).unwrap(), dir);
        assert!(runtime_folder(None, uid()).unwrap_err().contains("not set"));
        assert!(runtime_folder(Some("relative".into()), uid()).is_err());
        assert!(runtime_folder(Some(dir.clone().into()), uid().wrapping_add(1)).is_err(), "another account's folder");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        let open = runtime_folder(Some(dir.clone().into()), uid()).unwrap_err();
        assert!(open.contains("not a folder only this account can open"), "{open}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_window_answers_on_its_socket_which_only_its_account_can_open() {
        let dir = private("pipe-listen");
        let pipe = dir.join("w.sock").into_os_string().into_string().unwrap();
        // a socket a crashed window left: replaced
        drop(UnixListener::bind(&pipe).unwrap());
        listen(&pipe, |method, _| Some(json!({"ok": true, "result": method}))).unwrap();
        let m = std::fs::symlink_metadata(&pipe).unwrap();
        assert_eq!((m.mode() & 0o777, m.uid()), (0o600, uid()), "the owner's alone");
        let again = listen(&pipe, |_, _| None).unwrap_err();
        assert!(again.contains("another window already listens"), "{again}");

        let stream = open(&pipe).unwrap();
        assert_eq!(peer_uid(&stream), Some(uid()));
        (&stream).write_all(craft_control_protocol::request_line(1, Some(PROTOCOL_TOKEN), "doc", &json!({})).as_bytes()).unwrap();
        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert!(line.contains("\"doc\""), "{line}");
        (&stream).write_all(format!("{}\n", json!({"id": 2, "token": "f".repeat(64), "method": "doc", "params": {}})).as_bytes()).unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        assert!(line.contains("authentication failed"), "{line}");
        line.clear();
        assert_eq!(reader.read_line(&mut line).unwrap_or(0), 0, "a line without the token closes the connection: {line}");

        forget(&pipe);
        assert!(!Path::new(&pipe).exists(), "the window's own socket is deleted when it stops");
        std::fs::write(&pipe, b"not a socket").unwrap();
        assert!(listen(&pipe, |_, _| None).unwrap_err().contains("is not a socket"), "a file of another kind is left alone");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
