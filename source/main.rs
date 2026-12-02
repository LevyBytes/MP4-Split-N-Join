//! MP4 Split N Join: split an MP4 into parts without re-encoding.
//!
//! `mp4splitnjoin [video.mp4] [--control [--pipe <name>]]` opens the window, with the video
//! if one is given; with `--control` it also answers agents through the bridge.
//! `mp4splitnjoin --mcp [--bridge]` is the MCP server; `commands`, `describe`, `inspect` and `exec`
//! are the terminal's words (`cli.rs`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use mp4splitnjoin::{app, cli, mcp, settings};

/// The window and taskbar icon: `assets/icon.png` (drawn from `icon.svg`),
/// made smaller here with a good filter rather than left to the system. Explorer shows the same
/// picture from the icon resource `build.rs` puts in the program.
fn icon() -> Option<egui::IconData> {
    let img = image::load_from_memory_with_format(include_bytes!("../assets/icon.png"), image::ImageFormat::Png).ok()?.into_rgba8();
    let img = image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Lanczos3);
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

fn main() -> eframe::Result {
    // OS hardware decoders in front of FilmCraft's own (which take over for anything they don't do)
    let decoding = match filmcraft_platform::register() {
        filmcraft_platform::Availability::Available(name) => app::Decoding::Hardware(name.to_string()),
        filmcraft_platform::Availability::Unavailable(why) => app::Decoding::Software(why.to_string()),
    };
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let args: Vec<String> = raw.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    match args.first().map(String::as_str) {
        Some("--mcp") => std::process::exit(mcp::main(&args[1..], decoding)),
        Some(word) if cli::WORDS.contains(&word) => std::process::exit(cli::main(&args, decoding)),
        _ => {}
    }
    let control = args.iter().any(|a| a == "--control");
    let pipe = args.windows(2).find(|w| w[0] == "--pipe").map(|w| w[1].clone());
    // the video: the first word that is not an option or the pipe's name
    let file = raw.iter().enumerate().find(|(i, _)| !args[*i].starts_with("--") && !(*i > 0 && args[i - 1] == "--pipe")).map(|(_, a)| PathBuf::from(a));
    let settings = settings::Settings::load();
    let mut viewport = egui::ViewportBuilder::default().with_title("MP4 Split N Join").with_min_inner_size([960.0, 600.0]).with_drag_and_drop(true);
    if let Some(icon) = icon() {
        viewport = viewport.with_icon(icon);
    }
    let centered = match settings.window {
        Some(w) => {
            viewport = viewport.with_inner_size([w.width, w.height]).with_position([w.x, w.y]).with_maximized(w.maximized);
            false
        }
        None => {
            viewport = viewport.with_inner_size([1280.0, 800.0]);
            true
        }
    };
    let options = eframe::NativeOptions { viewport, centered, ..Default::default() };
    eframe::run_native(
        "MP4 Split N Join",
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(cc, settings, decoding, file);
            if control {
                app.start_control(pipe.as_deref());
            }
            Ok(Box::new(app))
        }),
    )
}
