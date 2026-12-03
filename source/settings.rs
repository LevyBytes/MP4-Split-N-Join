//! What the program can remember between runs: only with Remember settings on (in ⋯, off at
//! first), in `mp4splitnjoin.json` next to it (next to the AppImage file on Linux), with the
//! editing session. Nothing goes to the registry or the user profile.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::session::Session;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

/// Dark unless another is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    /// Follow Windows.
    System,
    Light,
    #[default]
    Dark,
}

impl ThemeChoice {
    pub fn preference(self) -> egui::ThemePreference {
        match self {
            ThemeChoice::System => egui::ThemePreference::System,
            ThemeChoice::Light => egui::ThemePreference::Light,
            ThemeChoice::Dark => egui::ThemePreference::Dark,
        }
    }
}

/// The frame rate a join plays at when its parts were recorded at different rates. Every frame
/// of every part is kept; a part recorded at another rate plays faster or slower.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RateChoice {
    /// The lowest of the parts' rates.
    Lowest,
    /// The highest of the parts' rates.
    #[default]
    Highest,
    /// [`Settings::custom_fps`].
    Custom,
}

fn thirty() -> f64 {
    30.0
}

/// A recording opened before, with what the empty window shows about it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recent {
    pub path: PathBuf,
    pub duration_ms: i64,
    pub bytes: u64,
    /// Seconds since 1970 when it was last opened.
    pub opened: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Folder of the last opened video.
    #[serde(default)]
    pub last_dir: Option<PathBuf>,
    /// Cut at keyframes instead of exact frames.
    #[serde(default)]
    pub key_frames_only: bool,
    /// Where the parts are written; the recording's own folder when unset.
    #[serde(default)]
    pub save_dir: Option<PathBuf>,
    #[serde(default)]
    pub theme: ThemeChoice,
    /// The window's language by its pack's tag (`de`, `pt-BR`); the system's when unset.
    #[serde(default)]
    pub language: Option<String>,
    /// Most recent first.
    #[serde(default)]
    pub recent: Vec<Recent>,
    #[serde(default)]
    pub window: Option<WindowPlace>,
    /// The joined video's frame rate when its parts' rates differ.
    #[serde(default)]
    pub join_rate: RateChoice,
    /// Frames a second for [`RateChoice::Custom`].
    #[serde(default = "thirty")]
    pub custom_fps: f64,
    /// The editing session at the last save; none while no video is open.
    #[serde(default, deserialize_with = "crate::session::lenient", skip_serializing_if = "Option::is_none")]
    pub session: Option<Session>,
    /// Tests and screenshots: never write the file.
    #[serde(skip)]
    pub no_save: bool,
    /// Remember settings (in ⋯): kept between runs only while this is on, which it is exactly
    /// when the file is there. Off at first, so the program writes nothing beside itself unasked.
    #[serde(skip)]
    pub remember: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { last_dir: None, key_frames_only: false, save_dir: None, theme: ThemeChoice::default(), language: None, recent: Vec::new(), window: None, join_rate: RateChoice::default(), custom_fps: thirty(), session: None, no_save: false, remember: false }
    }
}

const RECENT: usize = 8;

/// Where the settings go: beside the program (beside the AppImage file on Linux), or on Android in
/// the app's own storage.
fn file() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        crate::android::data_dir().map(|dir| dir.join("mp4splitnjoin.json"))
    }
    #[cfg(not(target_os = "android"))]
    {
        let exe = std::env::current_exe().ok()?;
        let folder = appimage_folder(&exe, std::env::var_os("APPIMAGE"), std::env::var_os("APPDIR")).unwrap_or(exe.parent()?.to_path_buf());
        Some(folder.join("mp4splitnjoin.json"))
    }
}

#[cfg_attr(target_os = "android", allow(dead_code))]
/// The folder of the AppImage file the program `exe` runs from, when it does: an AppImage runs it
/// from a folder that can't be written to (`mounted`, `APPDIR`), and gives the file's own path
/// (`image`, `APPIMAGE`).
fn appimage_folder(exe: &Path, image: Option<std::ffi::OsString>, mounted: Option<std::ffi::OsString>) -> Option<PathBuf> {
    let (image, mounted) = (PathBuf::from(image?), PathBuf::from(mounted?));
    (image.is_absolute() && mounted.is_absolute() && exe.starts_with(&mounted)).then(|| image.parent().map(Path::to_path_buf)).flatten()
}

/// Write `bytes` to `path` whole or not at all: into a file beside it, then put in its place, so a
/// crash or a full disk never leaves half a file.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let name = path.file_name().ok_or_else(|| format!("{}: not a file name", path.display()))?;
    let mut part = name.to_os_string();
    part.push(".part");
    let temporary = path.with_file_name(part);
    let written = std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&temporary);
        format!("{}: {e}", path.display())
    })
}

impl Settings {
    /// The settings next to the program, or the defaults (with Remember settings off) when there
    /// are none.
    pub fn load() -> Settings {
        file().map_or_else(Settings::default, |p| Settings::load_from(&p))
    }

    /// The settings in `path`: there means Remember settings is on, even when the file can't be
    /// read (it is then written again with the defaults).
    pub fn load_from(path: &Path) -> Settings {
        match std::fs::read(path) {
            Ok(bytes) => Settings { remember: true, ..serde_json::from_slice(&bytes).unwrap_or_default() },
            Err(_) => Settings::default(),
        }
    }

    /// Keep the settings for next time, when Remember settings is on. Best effort: a folder that
    /// can't be written to just forgets.
    pub fn save(&self) {
        if self.no_save || !self.remember {
            return;
        }
        if let Some(p) = file() {
            let _ = self.save_to(&p);
        }
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        write_whole(path, &json)
    }

    /// Turn Remember settings on (the file is written now) or off (the file is deleted now).
    pub fn set_remember(&mut self, on: bool) -> Result<(), String> {
        if self.no_save {
            self.remember = on;
            return Ok(());
        }
        let path = file().ok_or_else(|| crate::t!("error-no-folder"))?;
        self.set_remember_at(on, &path)
    }

    /// [`Settings::set_remember`] with the file at `path`. Turning it on stays off when the file
    /// can't be written.
    pub fn set_remember_at(&mut self, on: bool, path: &Path) -> Result<(), String> {
        self.remember = on;
        if on {
            let written = self.save_to(path);
            self.remember = written.is_ok();
            return written;
        }
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        }
    }

    /// Put `path` first in the recent list.
    pub fn remember(&mut self, path: &Path, duration_ms: i64, bytes: u64) {
        let opened = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.recent.retain(|r| r.path != path);
        self.recent.insert(0, Recent { path: path.to_path_buf(), duration_ms, bytes, opened });
        self.recent.truncate(RECENT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_unless_chosen() {
        assert_eq!(Settings::default().theme, ThemeChoice::Dark);
        assert_eq!(Settings::default().custom_fps, 30.0);
        let old: Settings = serde_json::from_str(r#"{"key_frames_only": true}"#).unwrap();
        assert_eq!(old.theme, ThemeChoice::Dark, "a settings file from before themes");
        let chosen: Settings = serde_json::from_str(r#"{"theme": "Light"}"#).unwrap();
        assert_eq!(chosen.theme, ThemeChoice::Light);
        assert_eq!((old.join_rate, old.custom_fps), (RateChoice::Highest, 30.0), "a settings file from before frame rates");
    }

    #[test]
    fn an_appimage_keeps_its_settings_beside_the_appimage_file() {
        let root = if cfg!(windows) { "C:\\" } else { "/" };
        let at = |p: &str| PathBuf::from(root).join(p);
        let exe = at("tmp/.mount_MP4abc/usr/bin/mp4splitnjoin");
        let image = Some(at("home/ana/Apps/MP4-Split-N-Join-0.1.0-x86_64.AppImage").into_os_string());
        let mounted = Some(at("tmp/.mount_MP4abc").into_os_string());
        assert_eq!(appimage_folder(&exe, image.clone(), mounted.clone()), Some(at("home/ana/Apps")));
        assert_eq!(appimage_folder(&at("opt/mp4splitnjoin"), image.clone(), mounted.clone()), None, "a program not in that AppImage keeps its own folder");
        assert_eq!(appimage_folder(&exe, None, mounted), None, "not started as an AppImage");
        assert_eq!(appimage_folder(&exe, Some("relative.AppImage".into()), Some(at("tmp/.mount_MP4abc").into_os_string())), None);
    }

    #[test]
    fn recent_keeps_eight_newest_first_without_repeats() {
        let mut s = Settings::default();
        for i in 0..10 {
            s.remember(Path::new(&format!("v{i}.mp4")), 1000, 1);
        }
        s.remember(Path::new("v5.mp4"), 1000, 1);
        let names: Vec<_> = s.recent.iter().map(|r| r.path.display().to_string()).collect();
        assert_eq!(names, ["v5.mp4", "v9.mp4", "v8.mp4", "v7.mp4", "v6.mp4", "v4.mp4", "v3.mp4", "v2.mp4"]);
    }

    #[test]
    fn settings_are_written_only_while_remember_settings_is_on() {
        // under build\, where Cargo writes (git ignored)
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("build").join("tmp").join("remember-settings");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mp4splitnjoin.json");
        let mut s = Settings::load_from(&path);
        assert!(!s.remember, "off when there is no file");
        s.theme = ThemeChoice::Light;
        s.set_remember_at(true, &path).unwrap();
        assert!(s.remember && path.is_file(), "written as soon as it is turned on");
        let again = Settings::load_from(&path);
        assert!(again.remember && again.theme == ThemeChoice::Light, "on, with the theme, next time");
        s.set_remember_at(false, &path).unwrap();
        assert!(!s.remember && !path.exists(), "turning it off deletes the file");
        s.set_remember_at(false, &path).unwrap();
        let blocked = dir.join("no-such-folder").join("mp4splitnjoin.json");
        assert!(s.set_remember_at(true, &blocked).is_err() && !s.remember, "stays off when the file can't be written");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
