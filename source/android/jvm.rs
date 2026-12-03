//! The calls into the app's Java: `Docs`, the documents and Check for updates' request, from any
//! part of the app (the window or agents), and `MainActivity`, the window's picker. Each call
//! attaches its thread to Java once, makes its references in a frame of its own that is freed after
//! it, and clears a Java exception it raised, which then fails the call.

use std::sync::OnceLock;
use std::time::Duration;

use jni::objects::{GlobalRef, JClass, JObject, JObjectArray, JString, JValue, JValueOwned};
use jni::{JNIEnv, JavaVM};

/// Java's VM and the `Docs` class, which `Docs.start` gives before the program runs in a process.
static DOCS: OnceLock<(JavaVM, GlobalRef)> = OnceLock::new();

/// Keeps Java's VM and the `Docs` class for the calls (from `Docs.start`).
pub(super) fn keep(vm: JavaVM, docs: GlobalRef) {
    let _ = DOCS.set((vm, docs));
}

/// The Java VM, from any thread, attached to Java for good.
pub(super) fn env() -> Result<(JNIEnv<'static>, &'static GlobalRef), String> {
    let (vm, docs) = DOCS.get().ok_or("the app's Java has not started the program")?;
    Ok((vm.attach_current_thread_permanently().map_err(|e| e.to_string())?, docs))
}

enum Arg<'a> {
    Str(&'a str),
    Int(i32),
}

/// Whose method it is.
#[derive(Clone, Copy)]
enum On {
    Docs,
    Activity,
}

/// `<on>.<name><signature>(args)`, its answer read by `read`.
fn call<R>(on: On, name: &str, signature: &str, args: &[Arg], read: impl FnOnce(&mut JNIEnv, JValueOwned) -> jni::errors::Result<R>) -> Result<R, String> {
    let (mut env, docs) = env()?;
    let activity = match on {
        On::Docs => None,
        On::Activity => {
            let app = super::APP.get().ok_or_else(|| format!("{name}: there is no window"))?;
            // SAFETY: android-activity's global reference to the current activity, which it keeps
            // while the activity lives; borrowed, never deleted here
            Some(unsafe { JObject::from_raw(app.activity_as_ptr().cast()) })
        }
    };
    let result = env.with_local_frame(8 + 2 * args.len() as i32, |env| -> jni::errors::Result<R> {
        let mut strings = Vec::new();
        for arg in args {
            if let Arg::Str(s) = arg {
                strings.push(JObject::from(env.new_string(s)?));
            }
        }
        let mut next = strings.iter();
        let values: Vec<JValue> = args
            .iter()
            .map(|a| match a {
                Arg::Str(_) => JValue::Object(next.next().expect("one string for each")),
                Arg::Int(i) => JValue::Int(*i),
            })
            .collect();
        let answer = match &activity {
            Some(activity) => env.call_method(activity, name, signature, &values)?,
            None => env.call_static_method(<&JClass>::from(docs.as_obj()), name, signature, &values)?,
        };
        read(env, answer)
    });
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result.map_err(|e| format!("{name}: {e}"))
}

fn string(env: &mut JNIEnv, object: JObject) -> jni::errors::Result<Option<String>> {
    if object.is_null() {
        return Ok(None);
    }
    let text = JString::from(object);
    let s: String = env.get_string(&text)?.into();
    env.delete_local_ref(text)?;
    Ok(Some(s))
}

fn strings(env: &mut JNIEnv, object: JObject) -> jni::errors::Result<Option<Vec<String>>> {
    if object.is_null() {
        return Ok(None);
    }
    let array = JObjectArray::from(object);
    let mut out = Vec::new();
    for i in 0..env.get_array_length(&array)? {
        let item = env.get_object_array_element(&array, i)?;
        out.push(string(env, item)?.unwrap_or_default());
    }
    Ok(Some(out))
}

const S: &str = "Ljava/lang/String;";

pub fn pick(what: i32, name: &str) -> Result<(), String> {
    call(On::Activity, "pick", &format!("(I{S})V"), &[Arg::Int(what), Arg::Str(name)], |_, v| v.v())
}

pub fn take_picked() -> Result<Option<Vec<String>>, String> {
    call(On::Activity, "takePicked", &format!("()[{S}"), &[], |env, v| strings(env, v.l()?))
}

/// A new file descriptor for `uri`, opened as `mode` says ("r", "rwt"); the caller owns it.
pub fn open_fd(uri: &str, mode: &str) -> Result<i32, String> {
    let fd = call(On::Docs, "openFd", &format!("({S}{S})I"), &[Arg::Str(uri), Arg::Str(mode)], |_, v| v.i())?;
    if fd >= 0 { Ok(fd) } else { Err(last_error()) }
}

fn last_error() -> String {
    call(On::Docs, "lastError", &format!("(){S}"), &[], |env, v| string(env, v.l()?)).ok().flatten().unwrap_or_default()
}

/// Whether the document `uri` is there (Android can still give its name).
pub fn exists(uri: &str) -> bool {
    call(On::Docs, "exists", &format!("({S})Z"), &[Arg::Str(uri)], |_, v| v.z()).unwrap_or(false)
}

/// The document in the folder `tree` named `name`, if there is one.
pub fn child(tree: &str, name: &str) -> Option<String> {
    call(On::Docs, "child", &format!("({S}{S}){S}"), &[Arg::Str(tree), Arg::Str(name)], |env, v| string(env, v.l()?)).ok().flatten()
}

/// A new document named `name` of type `mime` in the folder `tree`.
pub fn create_child(tree: &str, name: &str, mime: &str) -> Result<String, String> {
    let made = call(On::Docs, "createChild", &format!("({S}{S}{S}){S}"), &[Arg::Str(tree), Arg::Str(name), Arg::Str(mime)], |env, v| string(env, v.l()?))?;
    made.ok_or_else(last_error)
}

pub fn delete(uri: &str) -> Result<(), String> {
    if call(On::Docs, "delete", &format!("({S})Z"), &[Arg::Str(uri)], |_, v| v.z())? { Ok(()) } else { Err(last_error()) }
}

/// The provider's own id of the document `uri`, which two links to one document share.
pub fn document_id(uri: &str) -> Option<String> {
    call(On::Docs, "documentId", &format!("({S}){S}"), &[Arg::Str(uri)], |env, v| string(env, v.l()?)).ok().flatten()
}

/// The name of the folder `tree`, as the files app shows it.
pub fn tree_name(tree: &str) -> Option<String> {
    call(On::Docs, "treeName", &format!("({S}){S}"), &[Arg::Str(tree)], |env, v| string(env, v.l()?)).ok().flatten()
}

/// The name Android gives the document `uri`, empty when it can't be read.
pub fn name(uri: &str) -> String {
    call(On::Docs, "name", &format!("({S}){S}"), &[Arg::Str(uri)], |env, v| string(env, v.l()?)).ok().flatten().unwrap_or_default()
}

/// Whether `uri` is a folder's link (a tree), not one document's.
pub fn is_tree(uri: &str) -> bool {
    call(On::Docs, "isTree", &format!("({S})Z"), &[Arg::Str(uri)], |_, v| v.z()).unwrap_or(false)
}

pub fn show_folder(tree: &str) -> Result<(), String> {
    call(On::Activity, "showFolder", &format!("({S})V"), &[Arg::Str(tree)], |_, v| v.v())
}

pub fn fetch(url: &str, agent: &str, limit: usize, timeout: Duration) -> Result<(u16, String), String> {
    let limit = i32::try_from(limit).unwrap_or(i32::MAX);
    let millis = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
    let answer = call(On::Docs, "fetch", &format!("({S}{S}II)[{S}"), &[Arg::Str(url), Arg::Str(agent), Arg::Int(limit), Arg::Int(millis)], |env, v| strings(env, v.l()?))?;
    match answer.as_deref() {
        Some([status, body]) => match status.parse::<u16>() {
            Ok(0) | Err(_) => Err(body.clone()),
            Ok(code) => Ok((code, body.clone())),
        },
        _ => Err("no answer".to_owned()),
    }
}
