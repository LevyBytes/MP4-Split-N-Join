//! A recording made with ffmpeg for the window tests and screenshots: 1280×720 at 60 fps with the
//! frame number burnt in, a keyframe every 2 s, H.264 with B-frames and AAC sound.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use mp4splitnjoin::app::{App, Decoding};
use mp4splitnjoin::settings::{Settings, ThemeChoice};

/// Whether ffmpeg runs. Without it the tests that need it say so and pass, except on CI (where `CI`
/// is set, as GitHub Actions sets it): there it fails them, so a pass on CI means they ran.
pub fn has_ffmpeg() -> bool {
    let found = hidden(Command::new("ffmpeg").arg("-version")).output().is_ok_and(|o| o.status.success());
    assert!(found || std::env::var_os("CI").is_none(), "ffmpeg is not on PATH, and on CI the tests that need it must run");
    found
}

/// Child processes start without a window.
pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// `dir/name`, `seconds` long; made once.
pub fn recording(dir: &Path, name: &str, seconds: u32) -> PathBuf {
    recording_at(dir, name, seconds, "1280x720", 60)
}

/// [`recording`] at another picture size or frame rate (a keyframe every 2 s still).
pub fn recording_at(dir: &Path, name: &str, seconds: u32, size: &str, rate: u32) -> PathBuf {
    static MAKING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _making = MAKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    std::fs::create_dir_all(dir).unwrap();
    let out = dir.join(name);
    if out.exists() {
        return out;
    }
    let video = format!("testsrc2=size={size}:rate={rate}:duration={seconds}");
    let gop = (rate * 2).to_string();
    let sound = format!("sine=frequency=440:sample_rate=48000:duration={seconds}");
    let status = hidden(Command::new("ffmpeg").args(["-y", "-v", "error", "-f", "lavfi", "-i", &video, "-f", "lavfi", "-i", &sound]).args(["-map", "0:v", "-map", "1:a", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-g", &gop, "-keyint_min", &gop, "-sc_threshold", "0", "-bf", "2", "-c:a", "aac", "-b:a", "128k"])).arg(&out).status().unwrap();
    assert!(status.success(), "ffmpeg failed making {name}");
    out
}

/// Held while a window drawn with wgpu is open: such windows take turns, since the test program
/// crashed (an access violation) with three open at once.
pub fn drawing() -> std::sync::MutexGuard<'static, ()> {
    static DRAWING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    DRAWING.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The real window, drawn without a window on screen, in English. `render` adds wgpu so
/// `Harness::render` works (hold [`drawing`] while it is open).
pub fn window(file: Option<PathBuf>, theme: ThemeChoice, size: egui::Vec2, render: bool, prepare: impl FnOnce(&mut Settings)) -> Harness<'static, App> {
    window_decoding(Decoding::Software("FilmCraft".into()), file, theme, size, render, prepare)
}

/// [`window`], decoding as `decoding` says (as About shows it).
pub fn window_decoding(decoding: Decoding, file: Option<PathBuf>, theme: ThemeChoice, size: egui::Vec2, render: bool, prepare: impl FnOnce(&mut Settings)) -> Harness<'static, App> {
    // English whatever the system's language, as the tests find controls by their English names
    let mut settings = Settings { no_save: true, theme, language: Some("en".into()), ..Settings::default() };
    prepare(&mut settings);
    // the harness sets its own theme after the app is made: give it the one chosen
    let shown = if theme == ThemeChoice::Light { egui::Theme::Light } else { egui::Theme::Dark };
    let mut b = Harness::builder().with_size(size).with_pixels_per_point(1.0).with_theme(shown).with_max_steps(100_000);
    if render {
        b = b.wgpu();
    }
    let mut h = b.build_eframe(move |cc| App::new(cc, settings, decoding, file));
    h.step();
    h
}

/// Step frames until `done` (the player and the export work on their own threads).
pub fn until(h: &mut Harness<'_, App>, what: &str, done: impl Fn(&App) -> bool) {
    let start = Instant::now();
    while !done(h.state()) {
        assert!(start.elapsed() < Duration::from_secs(60), "timed out waiting for {what}");
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    h.step();
    h.step();
}
