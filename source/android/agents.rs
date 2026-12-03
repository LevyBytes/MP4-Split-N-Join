//! Agents on Android: the app's service (`AgentService.java`) gives each calling app's Messenger a
//! channel here, served on a thread of its own by an app without a window, as `--mcp` serves one
//! agent on Windows and Linux, with MCP `2026-07-28` ([`crate::mcp::handle_bound`]). Replies and
//! progress go back through `AgentService.reply`. A channel holds at most [`WAITING`] requests
//! while one runs; a cancellation is seen at once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use jni::JNIEnv;
use jni::objects::{GlobalRef, JClass, JString, JValue};
use jni::sys::jlong;
use serde_json::{Value, json};

use crate::app::App;
use crate::mcp::{Agent, Local, Stop};
use crate::settings::Settings;

/// Requests a channel holds while one runs; one more is answered as busy.
const WAITING: usize = 16;
/// The longest reply the service sends (`AgentService.MOST_OUT`).
const MOST_OUT: usize = 256 * 1024;

struct Channel {
    requests: SyncSender<String>,
    stop: Stop,
}

/// `AgentService`, for its replies.
static SERVICE: OnceLock<GlobalRef> = OnceLock::new();
static CHANNELS: LazyLock<Mutex<HashMap<i64, Channel>>> = LazyLock::new(Mutex::default);
static NEXT: AtomicI64 = AtomicI64::new(1);

fn channels() -> MutexGuard<'static, HashMap<i64, Channel>> {
    CHANNELS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `AgentService.open`: a new channel, and its number.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_AgentService_open(env: JNIEnv, class: JClass) -> jlong {
    if SERVICE.get().is_none()
        && let Ok(service) = env.new_global_ref(&class)
    {
        let _ = SERVICE.set(service);
    }
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let (requests, waiting) = mpsc::sync_channel(WAITING);
    let stop = Stop::default();
    let serving = stop.clone();
    if std::thread::Builder::new().name(format!("agent {number}")).spawn(move || serve(number, &waiting, serving)).is_ok() {
        channels().insert(number, Channel { requests, stop });
    }
    number
}

/// `AgentService.post`: one message of the channel's caller.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_AgentService_post(mut env: JNIEnv, _class: JClass, channel: jlong, rpc: JString) {
    let Ok(text) = env.get_string(&rpc).map(String::from) else { return };
    let busy = {
        let open = channels();
        let Some(c) = open.get(&channel) else { return };
        // a cancellation reaches the request it names at once, even while it runs
        if let Ok(msg) = serde_json::from_str::<Value>(&text)
            && msg["method"] == "notifications/cancelled"
        {
            c.stop.cancel(&msg["params"]["requestId"]);
            return;
        }
        match c.requests.try_send(text) {
            Err(TrySendError::Full(text)) => text,
            Ok(()) | Err(TrySendError::Disconnected(_)) => return,
        }
    };
    if let Some(id) = serde_json::from_str::<Value>(&busy).ok().and_then(|m| m.get("id").cloned()) {
        reply(channel, &refusal(id, &format!("busy: this caller already has {WAITING} requests waiting; send more when they are answered")));
    }
}

/// `AgentService.close`: the caller is gone or unbound; its running request stops.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_AgentService_close(_env: JNIEnv, _class: JClass, channel: jlong) {
    if let Some(c) = channels().remove(&channel) {
        c.stop.close();
    }
}

/// A channel's requests, answered in turn until the channel closes.
fn serve(number: i64, waiting: &Receiver<String>, stop: Stop) {
    let app = App::without_window(Settings::load(), super::decoding());
    let mut agent = Agent::new(Box::new(Local(app)), stop).notifying(move |line| reply(number, line));
    for line in waiting {
        if let Some(answer) = crate::mcp::handle_bound(&mut agent, &line) {
            reply(number, &fitted(answer));
        }
    }
}

fn refusal(id: Value, message: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": message}}).to_string()
}

/// `answer` when the service can send it, or an error saying why not.
fn fitted(answer: String) -> String {
    if answer.len() <= MOST_OUT {
        return answer;
    }
    let id = serde_json::from_str::<Value>(&answer).ok().and_then(|m| m.get("id").cloned()).unwrap_or(Value::Null);
    refusal(id, &format!("the reply is longer than the {} KiB the app sends: ask for less (a narrower picture, fewer frames)", MOST_OUT / 1024))
}

/// `AgentService.reply(channel, rpc)`, from this thread.
fn reply(channel: i64, rpc: &str) {
    let Some(service) = SERVICE.get() else { return };
    let Ok((mut env, _)) = super::jvm::env() else { return };
    let sent = env.with_local_frame(4, |env| -> jni::errors::Result<()> {
        let text = env.new_string(rpc)?;
        env.call_static_method(<&JClass>::from(service.as_obj()), "reply", "(JLjava/lang/String;)V", &[JValue::Long(channel), JValue::Object(&text)])?;
        Ok(())
    });
    if sent.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}
