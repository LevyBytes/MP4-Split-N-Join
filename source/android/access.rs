//! Screen readers on Android (TalkBack): AccessKit's Android adapter on the view NativeActivity
//! draws in, given egui's description of the window each frame, with the screen reader's actions
//! (activate, focus, scroll, set a value) passed back to egui as input. The window's description is
//! the one Windows and Linux screen readers read; on Android eframe has no bridge of its own without
//! GameActivity.
//!
//! The adapter is made when `MainActivity` hands over its view (`Docs.accessibility`), on Android's
//! UI thread: there Java's class loader finds AccessKit's `Delegate` class, which the program's own
//! thread cannot. It starts when a screen reader first asks for the window: egui then describes
//! each frame, and [`Bridge`] passes each description on.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use accesskit_android::InjectingAdapter;
use egui::accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use jni::JNIEnv;
use jni::objects::{JClass, JObject};

/// The adapter, made on the UI thread and given egui's descriptions on the program's thread.
struct Shared(InjectingAdapter);

// SAFETY: the adapter's one field that is not Send is a reference to AccessKit's `Delegate` class,
// which points into a JNI global reference AccessKit keeps in a static for the life of the process;
// a global reference may be used from any thread. Its other fields (the Java VM, a weak reference to
// the view, a handle and a mutex) are Send, and AccessKit says none of its functions assume which
// thread calls them.
unsafe impl Send for Shared {}

static ADAPTER: Mutex<Option<Shared>> = Mutex::new(None);
/// A screen reader asked for the window: egui is to describe it from the next frame.
static WANTED: AtomicBool = AtomicBool::new(false);
/// The screen reader's actions, for egui's next frame.
static ACTIONS: Mutex<Vec<ActionRequest>> = Mutex::new(Vec::new());

/// The window drawn again soon, if it runs.
fn wake() {
    if let Some(ctx) = super::WINDOW.lock().ok().and_then(|w| w.clone()) {
        ctx.request_repaint();
    }
}

struct Activation;

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        WANTED.store(true, Ordering::Release);
        wake();
        // the adapter shows an empty window until egui's first description comes
        None
    }
}

struct Actions;

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut actions) = ACTIONS.lock() {
            actions.push(request);
        }
        wake();
    }
}

/// `Docs.accessibility` (Java), from `MainActivity.onCreate`: the view NativeActivity draws in.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_Docs_accessibility(mut env: JNIEnv, _class: JClass, host: JObject) {
    let adapter = InjectingAdapter::new(&mut env, &host, Activation, Actions);
    if let Ok(mut shared) = ADAPTER.lock() {
        *shared = Some(Shared(adapter));
    }
}

/// egui's side of the adapter: actions in before each frame, the description out after it.
struct Bridge;

impl egui::Plugin for Bridge {
    fn debug_name(&self) -> &'static str {
        "screen readers"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if WANTED.swap(false, Ordering::AcqRel) {
            ctx.enable_accesskit();
            ctx.request_repaint();
        }
        if let Ok(mut actions) = ACTIONS.lock() {
            input.events.extend(actions.drain(..).map(egui::Event::AccessKitActionRequest));
        }
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        let Some(update) = output.platform_output.accesskit_update.take() else {
            return;
        };
        if let Ok(mut shared) = ADAPTER.lock()
            && let Some(Shared(adapter)) = shared.as_mut()
        {
            adapter.update_if_active(|| update);
        }
    }
}

/// Each frame: the bridge to the adapter added to the window once.
pub fn screen_readers(ctx: &egui::Context) {
    if ctx.plugin_opt::<Bridge>().is_none() {
        ctx.add_plugin(Bridge);
    }
}
