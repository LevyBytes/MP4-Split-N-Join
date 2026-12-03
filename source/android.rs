//! Android: the program's start, which Android's NativeActivity calls through android-activity
//! ([`android_main`]), and what the app's Java activity (`android/app/src/main/java`,
//! `MainActivity`) does for it: Android's document picker, the documents and folders it gives
//! ([`docs`]), opening a folder in the files app and Check for updates' one request. The window is
//! the one Windows and Linux show, in landscape, made to fit the screen ([`fit_screen`]), and
//! described to screen readers ([`screen_readers`]). Agents' apps reach the app through its service
//! ([`agents`]).

mod access;
mod agents;
pub mod docs;
mod jvm;

pub use access::screen_readers;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use winit::platform::android::activity::AndroidApp;

use crate::app::{App, Decoding};
use crate::settings::Settings;

static DATA: OnceLock<PathBuf> = OnceLock::new();
/// The app as android-activity gives it: its Java VM and the activity, for [`jvm`]'s calls.
static APP: OnceLock<AndroidApp> = OnceLock::new();

/// The app's own folder in Android's storage for it, where its settings go.
pub fn data_dir() -> Option<&'static Path> {
    DATA.get().map(PathBuf::as_path)
}

/// Android's start of the program: as `main` on Windows and Linux, with no terminal words.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    std::panic::set_hook(Box::new(|info| log(&format!("panic: {info}"))));
    if let Some(dir) = app.internal_data_path() {
        let _ = DATA.set(dir);
    }
    let _ = APP.set(app.clone());
    let decoding = decoding();
    let settings = Settings::load();
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("MP4 Split N Join"), android_app: Some(app), ..Default::default() };
    if let Err(e) = eframe::run_native("MP4 Split N Join", options, Box::new(move |cc| Ok(Box::new(App::new(cc, settings, decoding, None))))) {
        log(&format!("the window could not start: {e}"));
    }
}

/// The decoding the program has on this device, found once in a process.
fn decoding() -> Decoding {
    static FOUND: OnceLock<Decoding> = OnceLock::new();
    FOUND
        .get_or_init(|| match filmcraft_platform::register() {
            filmcraft_platform::Availability::Available(name) => Decoding::Hardware(name.to_string()),
            filmcraft_platform::Availability::Unavailable(why) => Decoding::Software(why.to_string()),
        })
        .clone()
}

/// `Docs.start` (Java), before the program runs in a process, the window's or the agents' service's:
/// Java's VM and the `Docs` class for the calls into Java, and the app's own folder.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_Docs_start(mut env: jni::JNIEnv, class: jni::objects::JClass, files: jni::objects::JString) {
    if let (Ok(vm), Ok(docs)) = (env.get_java_vm(), env.new_global_ref(&class)) {
        jvm::keep(vm, docs);
    }
    if let Ok(files) = env.get_string(&files) {
        let _ = DATA.set(PathBuf::from(String::from(files)));
    }
}

/// The window's context while it runs, so Java can wake it ([`Java_levybytes_mp4snj_Docs_wake`]).
static WINDOW: std::sync::Mutex<Option<egui::Context>> = std::sync::Mutex::new(None);

/// Kept each frame (a context is a shared handle, so this is cheap).
pub fn keep_window(ctx: &egui::Context) {
    if let Ok(mut window) = WINDOW.lock() {
        *window = Some(ctx.clone());
    }
}

/// `Docs.wake` (Java): something came for the window while it was idle, a video a files app opened
/// with the app while it ran, so the window draws a frame and takes it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_levybytes_mp4snj_Docs_wake(_env: jni::JNIEnv, _class: jni::objects::JClass) {
    if let Some(ctx) = WINDOW.lock().ok().and_then(|w| w.clone()) {
        ctx.request_repaint();
    }
}

/// A line in Android's log (logcat), tagged MP4SplitNJoin.
pub fn log(text: &str) {
    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(priority: std::ffi::c_int, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> std::ffi::c_int;
    }
    const WARN: std::ffi::c_int = 5;
    let text = std::ffi::CString::new(text.replace('\0', " ")).unwrap_or_default();
    // SAFETY: both strings end in a NUL and outlive the call
    unsafe { __android_log_write(WARN, c"MP4SplitNJoin".as_ptr(), text.as_ptr()) };
}

/// The window's pixels per point for the screen: the layout Windows and Linux use needs 960 by
/// 600 points, so a phone's points are made smaller until it fits, never larger than Android's own.
pub fn fit_screen(ctx: &egui::Context) {
    let native = ctx.native_pixels_per_point().unwrap_or(1.0);
    let pixels = ctx.content_rect().size() * ctx.pixels_per_point();
    if pixels.x < 1.0 || pixels.y < 1.0 {
        return;
    }
    let want = (pixels.x / 960.0).min(pixels.y / 600.0).min(native).max(0.5);
    if (ctx.pixels_per_point() - want).abs() > 0.01 {
        ctx.set_pixels_per_point(want);
    }
}

/// Android's document picker asked for `what` (see `MainActivity.pick`); `name` is the file name a
/// new session file is offered.
pub fn pick(what: i32, name: &str) -> Result<(), String> {
    jvm::pick(what, name)
}

/// What the picker last gave, and a video Android asked the app to open (from a files app):
/// the kind asked for and the paths of the chosen documents or folder, none when cancelled.
#[derive(Default)]
pub struct Picks {
    last: Option<Instant>,
}

impl Picks {
    /// Asked at most four times a second.
    pub fn take(&mut self) -> Option<(i32, Vec<PathBuf>)> {
        if self.last.is_some_and(|t| t.elapsed() < Duration::from_millis(250)) {
            return None;
        }
        self.last = Some(Instant::now());
        let mut words = jvm::take_picked().ok().flatten()?.into_iter();
        let what: i32 = words.next()?.parse().ok()?;
        let mut paths = Vec::new();
        while let (Some(uri), Some(name)) = (words.next(), words.next()) {
            paths.push(if what == 2 { docs::tree_path(&uri) } else { docs::doc_path(&uri, &name) });
        }
        Some((what, paths))
    }
}

/// The folder `path` (a folder Android's picker gave) opened in the files app.
pub fn show_folder(path: &Path) {
    if let Some(tree) = docs::tree_of(path) {
        let _ = jvm::show_folder(&tree);
    }
}

/// Check for updates' request: the status and the body of a GET of `url`, at most `limit` bytes,
/// over HTTPS with the certificate checked by Android.
pub fn fetch(url: &str, agent: &str, limit: usize, timeout: Duration) -> Result<(u16, String), String> {
    jvm::fetch(url, agent, limit, timeout)
}
