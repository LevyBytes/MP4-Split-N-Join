//! The bridge's channel on Windows: a named pipe on this computer that only this Windows account
//! may open, named for the account and the Windows session, refusing other computers.

use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{IDLE, MAX_CONNECTIONS, MAX_LINE, PROTOCOL_TOKEN};

/// An agent's end of the pipe.
pub(super) type Stream = File;

/// The pipe `--pipe <name>` names.
pub(super) fn place(name: &str) -> Result<String, String> {
    Ok(format!(r"\\.\pipe\mp4splitnjoin-{name}"))
}

/// The pipe for this account and Windows session.
pub(super) fn account_pipe() -> Result<String, String> {
    let mut session = 0u32;
    // SAFETY: this process's id, and a place for its session's.
    if unsafe { win::ProcessIdToSessionId(std::process::id(), &mut session) } == 0 {
        return Err(format!("cannot read this Windows session (error {})", unsafe { win::GetLastError() }));
    }
    Ok(format!(r"\\.\pipe\mp4splitnjoin-{}-{session}", user_sid()?))
}

/// Open the window's end of `pipe`.
pub(super) fn open(pipe: &str) -> std::io::Result<Stream> {
    std::fs::OpenOptions::new().read(true).write(true).open(pipe)
}

/// Every connection is taken (the window serves four at once).
pub(super) fn busy(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(win::ERROR_PIPE_BUSY as i32)
}

/// Nothing to tidy: a pipe goes when the window ends.
pub(super) fn forget(_pipe: &str) {}

#[allow(non_snake_case, clippy::upper_case_acronyms)]
mod win {
    use core::ffi::c_void;
    pub type HANDLE = *mut c_void;
    pub type BOOL = i32;

    #[repr(C)]
    pub struct SECURITY_ATTRIBUTES {
        pub nLength: u32,
        pub lpSecurityDescriptor: *mut c_void,
        pub bInheritHandle: BOOL,
    }

    #[repr(C)]
    pub struct SID_AND_ATTRIBUTES {
        pub Sid: *mut c_void,
        pub Attributes: u32,
    }

    pub const PIPE_ACCESS_DUPLEX: u32 = 0x3;
    pub const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
    pub const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x8;
    pub const ERROR_PIPE_CONNECTED: u32 = 535;
    pub const ERROR_PIPE_BUSY: u32 = 231;
    pub const ERROR_ACCESS_DENIED: u32 = 5;
    pub const TOKEN_QUERY: u32 = 0x0008;
    pub const TOKEN_USER: u32 = 1;
    pub const SDDL_REVISION_1: u32 = 1;
    pub const SE_KERNEL_OBJECT: u32 = 6;
    pub const DACL_SECURITY_INFORMATION: u32 = 4;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn CreateNamedPipeW(name: *const u16, open_mode: u32, pipe_mode: u32, max_instances: u32, out_size: u32, in_size: u32, timeout: u32, sa: *const SECURITY_ATTRIBUTES) -> HANDLE;
        pub fn ConnectNamedPipe(pipe: HANDLE, overlapped: *mut c_void) -> BOOL;
        pub fn GetLastError() -> u32;
        pub fn CloseHandle(h: HANDLE) -> BOOL;
        pub fn GetCurrentProcess() -> HANDLE;
        pub fn LocalFree(mem: *mut c_void) -> *mut c_void;
        pub fn CancelIoEx(h: HANDLE, overlapped: *mut c_void) -> BOOL;
        pub fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> BOOL;
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        pub fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> BOOL;
        pub fn GetTokenInformation(token: HANDLE, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> BOOL;
        pub fn ConvertSidToStringSidW(sid: *mut c_void, out: *mut *mut u16) -> BOOL;
        pub fn ConvertStringSidToSidW(sid: *const u16, out: *mut *mut c_void) -> BOOL;
        pub fn ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl: *const u16, revision: u32, sd: *mut *mut c_void, size: *mut u32) -> BOOL;
        pub fn GetSecurityInfo(handle: HANDLE, object_type: u32, info: u32, owner: *mut *mut c_void, group: *mut *mut c_void, dacl: *mut *mut c_void, sacl: *mut *mut c_void, sd: *mut *mut c_void) -> u32;
        pub fn ConvertSecurityDescriptorToStringSecurityDescriptorW(sd: *mut c_void, revision: u32, info: u32, out: *mut *mut u16, len: *mut u32) -> BOOL;
    }

    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// A string Windows allocated with LocalAlloc, read and freed.
    ///
    /// # Safety
    /// `p` is a NUL-terminated wide string from LocalAlloc, or null.
    pub unsafe fn take_wide(p: *mut u16) -> Option<String> {
        if p.is_null() {
            return None;
        }
        let mut n = 0;
        // SAFETY: the caller's string ends with a NUL.
        while unsafe { *p.add(n) } != 0 {
            n += 1;
        }
        // SAFETY: `n` u16s were just read from it.
        let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) });
        // SAFETY: LocalAlloc'd, as the caller says.
        unsafe { LocalFree(p.cast()) };
        Some(s)
    }
}

/// This account's security identifier, as `S-1-5-21-…`.
pub fn user_sid() -> Result<String, String> {
    let mut token: win::HANDLE = std::ptr::null_mut();
    // SAFETY: the pseudo handle of this process, and a place for the token handle.
    if unsafe { win::OpenProcessToken(win::GetCurrentProcess(), win::TOKEN_QUERY, &mut token) } == 0 {
        return Err(format!("cannot read this account (error {})", unsafe { win::GetLastError() }));
    }
    let mut buf = vec![0u64; 128];
    let mut len = 0u32;
    // SAFETY: `buf` is 1 KiB, as passed; the token was just opened.
    let ok = unsafe { win::GetTokenInformation(token, win::TOKEN_USER, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut len) };
    // SAFETY: opened above.
    unsafe { win::CloseHandle(token) };
    if ok == 0 {
        return Err(format!("cannot read this account (error {})", unsafe { win::GetLastError() }));
    }
    // SAFETY: TOKEN_USER begins with a SID_AND_ATTRIBUTES, which `buf` (8 byte aligned) holds.
    let sid = unsafe { (*(buf.as_ptr().cast::<win::SID_AND_ATTRIBUTES>())).Sid };
    // SAFETY: `sid` points into `buf`, alive here.
    unsafe { sid_text(sid) }.ok_or_else(|| "cannot read this account's identifier".into())
}

/// The identifier `sid` points to, written in full (`S-1-5-21-…`).
///
/// # Safety
/// `sid` points to a valid identifier for the length of the call.
unsafe fn sid_text(sid: *mut core::ffi::c_void) -> Option<String> {
    let mut text: *mut u16 = std::ptr::null_mut();
    // SAFETY: a valid identifier, as the caller says.
    if unsafe { win::ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return None;
    }
    // SAFETY: allocated by ConvertSidToStringSidW.
    unsafe { win::take_wide(text) }
}

/// `sddl` with the account that ends each `(…)` entry written in full. Windows writes some
/// accounts by a short name, such as `LA` for the built-in Administrator that GitHub's Windows
/// runners run as, where [`user_sid`] always gives the full identifier.
fn full_sids(sddl: &str) -> Result<String, String> {
    let unreadable = || "cannot read the pipe's access list".to_owned();
    let mut out = String::new();
    let mut rest = sddl;
    while let Some(open) = rest.find('(') {
        let close = open + rest[open..].find(')').ok_or_else(unreadable)?;
        let entry = &rest[open..close];
        let at = entry.rfind(';').ok_or_else(unreadable)? + 1;
        let account = win::wide(&entry[at..]);
        let mut sid: *mut core::ffi::c_void = std::ptr::null_mut();
        // SAFETY: a NUL-terminated account, short name or full; Windows allocates `sid`.
        if unsafe { win::ConvertStringSidToSidW(account.as_ptr(), &mut sid) } == 0 {
            return Err(unreadable());
        }
        // SAFETY: `sid` was just made, and is freed right after.
        let full = unsafe { sid_text(sid) };
        // SAFETY: allocated by ConvertStringSidToSidW.
        unsafe { win::LocalFree(sid) };
        out.push_str(&rest[..open]);
        out.push_str(&entry[..at]);
        out.push_str(&full.ok_or_else(unreadable)?);
        rest = &rest[close..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The access list of the pipe `file` is an end of, as SDDL with each account in full
/// (`D:P(A;;FA;;;S-1-5-21-…)`).
pub fn access_of(file: &File) -> Result<String, String> {
    use std::os::windows::io::AsRawHandle;
    let mut sd: *mut core::ffi::c_void = std::ptr::null_mut();
    let null = std::ptr::null_mut();
    // SAFETY: an open handle; Windows allocates `sd`.
    let e = unsafe { win::GetSecurityInfo(file.as_raw_handle(), win::SE_KERNEL_OBJECT, win::DACL_SECURITY_INFORMATION, null, null, null, null, &mut sd) };
    if e != 0 {
        return Err(format!("cannot read the pipe's access list (error {e})"));
    }
    let mut text: *mut u16 = std::ptr::null_mut();
    // SAFETY: `sd` came from GetSecurityInfo.
    let ok = unsafe { win::ConvertSecurityDescriptorToStringSecurityDescriptorW(sd, win::SDDL_REVISION_1, win::DACL_SECURITY_INFORMATION, &mut text, std::ptr::null_mut()) };
    // SAFETY: allocated by GetSecurityInfo.
    unsafe { win::LocalFree(sd) };
    if ok == 0 {
        return Err("cannot read the pipe's access list".into());
    }
    // SAFETY: allocated by the conversion.
    let sddl = unsafe { win::take_wide(text) }.ok_or("cannot read the pipe's access list")?;
    full_sids(&sddl)
}

/// The window's side: makes the pipe `pipe` (see [`super::pipe_name`]) and answers each request
/// with `handle` (`None` once the window is gone), on threads of its own. Refused when another
/// window already has that pipe.
pub fn listen(pipe: &str, handle: impl Fn(String, Value) -> Option<Value> + Clone + Send + 'static) -> Result<(), String> {
    use std::os::windows::io::FromRawHandle;
    // only this account, with full access; nobody else at all
    let sddl = win::wide(&format!("D:P(A;;GA;;;{})", user_sid()?));
    let mut sd: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: a NUL-terminated SDDL string; Windows allocates `sd`, kept for the program's life.
    if unsafe { win::ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), win::SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) } == 0 {
        return Err(format!("cannot make the pipe's access list (error {})", unsafe { win::GetLastError() }));
    }
    let sd = sd as usize; // sent to the listening thread, never freed
    let name = win::wide(pipe);
    let make = move |first: bool| -> Result<File, u32> {
        let sa = win::SECURITY_ATTRIBUTES { nLength: size_of::<win::SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd as *mut core::ffi::c_void, bInheritHandle: 0 };
        let open = win::PIPE_ACCESS_DUPLEX | if first { win::FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
        // SAFETY: a NUL-terminated name and a live security descriptor.
        let h = unsafe { win::CreateNamedPipeW(name.as_ptr(), open, win::PIPE_REJECT_REMOTE_CLIENTS, MAX_CONNECTIONS, 1 << 16, 1 << 16, 0, &sa) };
        if h as isize == -1 {
            return Err(unsafe { win::GetLastError() });
        }
        // SAFETY: a new handle, owned by the File from here on.
        Ok(unsafe { File::from_raw_handle(h) })
    };
    let first = make(true).map_err(|e| if e == win::ERROR_ACCESS_DENIED { format!("another window already listens on {pipe}: one window at a time is started with --control (another can have its own with --pipe <name>)") } else { format!("cannot make the pipe {pipe} (error {e})") })?;
    std::thread::Builder::new()
        .name("control".into())
        .spawn(move || {
            let mut next = Some(first);
            loop {
                let file = match next.take().map_or_else(|| make(false), Ok) {
                    Ok(f) => f,
                    Err(e) if e == win::ERROR_PIPE_BUSY => {
                        // four connections already: wait for one to end
                        std::thread::sleep(Duration::from_millis(200));
                        continue;
                    }
                    Err(_) => return,
                };
                use std::os::windows::io::AsRawHandle;
                // SAFETY: a pipe handle just made, waiting synchronously.
                let connected = unsafe { win::ConnectNamedPipe(file.as_raw_handle(), std::ptr::null_mut()) } != 0 || unsafe { win::GetLastError() } == win::ERROR_PIPE_CONNECTED;
                if !connected {
                    continue;
                }
                let handle = handle.clone();
                let _ = std::thread::Builder::new().name("control connection".into()).spawn(move || serve(file, handle));
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// One connection: requests until it ends, is idle for [`IDLE`] or sends something that is not a
/// request.
fn serve(file: File, handle: impl Fn(String, Value) -> Option<Value>) {
    use std::os::windows::io::AsRawHandle;
    let file = Arc::new(file);
    let start = Instant::now();
    let last = Arc::new(AtomicU64::new(0));
    let (busy, done) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let raw = file.as_raw_handle() as usize;
    let watchdog = {
        let (last, busy, done) = (last.clone(), busy.clone(), done.clone());
        std::thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
                let idle = (start.elapsed().as_millis() as u64).saturating_sub(last.load(Ordering::Relaxed));
                if !busy.load(Ordering::Relaxed) && idle > IDLE.as_millis() as u64 {
                    // ends the read or write waiting on this pipe; the connection closes
                    // SAFETY: the handle stays open until `done` is set and this thread is joined.
                    unsafe { win::CancelIoEx(raw as win::HANDLE, std::ptr::null_mut()) };
                    last.store(start.elapsed().as_millis() as u64, Ordering::Relaxed);
                }
            }
        })
    };
    craft_control_protocol::serve_lines(&*file, &*file, PROTOCOL_TOKEN, MAX_LINE, |method, params| {
        busy.store(true, Ordering::Relaxed);
        let reply = handle(method, params);
        last.store(start.elapsed().as_millis() as u64, Ordering::Relaxed);
        busy.store(false, Ordering::Relaxed);
        reply
    });
    done.store(true, Ordering::Relaxed);
    let _ = watchdog.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pipe_is_named_for_this_account_and_session() {
        assert_eq!(place("test-1").unwrap(), r"\\.\pipe\mp4splitnjoin-test-1");
        let own = account_pipe().unwrap();
        assert!(own.starts_with(&format!(r"\\.\pipe\mp4splitnjoin-{}-", user_sid().unwrap())), "{own}");
    }

    #[test]
    fn an_access_list_names_each_account_in_full() {
        // the built-in Administrator, which GitHub's Windows runners run as, is written `LA`
        let admin = full_sids("D:P(A;;FA;;;LA)").unwrap();
        assert!(admin.starts_with("D:P(A;;FA;;;S-1-5-21-") && admin.ends_with("-500)"), "{admin}");
        assert_eq!(full_sids("D:(A;;GA;;;WD)(A;;GR;;;SY)").unwrap(), "D:(A;;GA;;;S-1-1-0)(A;;GR;;;S-1-5-18)");
        // an account already in full stays as it is
        let own = format!("D:P(A;;FA;;;{})", user_sid().unwrap());
        assert_eq!(full_sids(&own).unwrap(), own);
    }
}
