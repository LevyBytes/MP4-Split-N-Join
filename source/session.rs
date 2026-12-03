//! The editing session: the open videos with their split points, skipped parts and playheads, the
//! tab shown, Split or Join mode and the join. Kept in `mp4splitnjoin.json` while Remember settings
//! is on, and in the session files ⋯ ▸ Export session… writes and Import session… opens.
//!
//! Times are whole ticks, as the program keeps them, so a split point comes back on the frame it
//! was on. The file says what it is and its format, so a file that is not a session, or one a newer
//! version wrote, is refused before anything changes.

use std::path::{Path, PathBuf};

use filmcraft_time::{TICKS_PER_SECOND, Tick};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::t;

/// What a session file says it is.
pub const KIND: &str = "MP4 Split N Join session";
/// The format this version writes and reads.
pub const FORMAT: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedMode {
    Split,
    Join,
}

/// One open video.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedVideo {
    pub path: PathBuf,
    /// Its size and length when saved: a file that has another is not the one the split points
    /// were made on.
    pub bytes: u64,
    pub duration: i64,
    /// Split points, ascending.
    pub points: Vec<i64>,
    /// Parts left out, by their end, ascending.
    pub skipped: Vec<i64>,
    pub playhead: i64,
}

/// One part in the join.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedPiece {
    /// Its video's place in [`Session::videos`], from 1.
    pub video: usize,
    /// The part's number in that video when it was added.
    pub part: usize,
    pub start: i64,
    pub end: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub kind: String,
    pub format: u32,
    /// The unit of every time in the file.
    pub ticks_per_second: i64,
    /// In tab order.
    pub videos: Vec<SavedVideo>,
    /// The tab shown, from 1.
    pub shown: usize,
    pub mode: SavedMode,
    pub join: Vec<SavedPiece>,
    pub join_playhead: i64,
}

impl Session {
    /// A session of `videos`, with nothing in the join.
    pub fn new(videos: Vec<SavedVideo>) -> Session {
        Session { kind: KIND.to_owned(), format: FORMAT, ticks_per_second: TICKS_PER_SECOND, videos, shown: 1, mode: SavedMode::Split, join: Vec::new(), join_playhead: 0 }
    }

    /// `ticks` of this file as the program's time.
    pub fn time(&self, ticks: i64) -> Tick {
        if self.ticks_per_second == TICKS_PER_SECOND { Tick(ticks) } else { Tick::from_rational(ticks, 1, self.ticks_per_second) }
    }

    /// The session in `value`, or why it is not one this version opens, in the window's language.
    pub fn from_value(value: Value) -> Result<Session, String> {
        if value.get("kind").and_then(Value::as_str) != Some(KIND) {
            return Err(t!("session-not-session"));
        }
        let format = value.get("format").and_then(Value::as_u64).unwrap_or(0);
        if format > u64::from(FORMAT) {
            return Err(t!("session-newer"));
        }
        let s: Session = serde_json::from_value(value).map_err(|e| t!("session-unreadable", reason = e.to_string()))?;
        if s.format != FORMAT || s.ticks_per_second <= 0 {
            return Err(t!("session-unreadable", reason = format!("format {}, {} ticks a second", s.format, s.ticks_per_second)));
        }
        Ok(s)
    }

    /// The session file at `path`.
    pub fn read(path: &Path) -> Result<Session, String> {
        let bytes = crate::files::read(path).map_err(|e| format!("{}: {e}", crate::files::shown(path)))?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| t!("session-not-session"))?;
        Session::from_value(value)
    }

    /// Write the session to `path`, whole or not at all.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        crate::files::write_whole(path, &json)
    }

    /// Where video `v` is now: where it was saved, or, when it is not there, a file of the same
    /// name in `beside` (the session file's folder), so recordings moved with their session file
    /// are found.
    pub fn locate(v: &SavedVideo, beside: Option<&Path>) -> Option<PathBuf> {
        if crate::files::is_file(&v.path) {
            return Some(v.path.clone());
        }
        let moved = beside?.join(v.path.file_name()?);
        crate::files::is_file(&moved).then_some(moved)
    }
}

/// A saved session in the settings file: one this version cannot read is left out, so the rest of
/// the settings still load.
pub fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Session>, D::Error> {
    let value = Option::<Value>::deserialize(d)?;
    Ok(value.and_then(|v| Session::from_value(v).ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Session {
        let video = SavedVideo { path: PathBuf::from("match.mp4"), bytes: 1000, duration: 12 * TICKS_PER_SECOND, points: vec![TICKS_PER_SECOND, 5 * TICKS_PER_SECOND], skipped: vec![5 * TICKS_PER_SECOND], playhead: 3 * TICKS_PER_SECOND };
        Session { join: vec![SavedPiece { video: 1, part: 3, start: 5 * TICKS_PER_SECOND, end: 12 * TICKS_PER_SECOND }], mode: SavedMode::Join, ..Session::new(vec![video]) }
    }

    #[test]
    fn a_session_reads_back_as_it_was_written() {
        let s = sample();
        let text = serde_json::to_string_pretty(&s).unwrap();
        assert!(text.contains("\"kind\": \"MP4 Split N Join session\"") && text.contains("\"mode\": \"join\""), "{text}");
        assert_eq!(Session::from_value(serde_json::from_str(&text).unwrap()).unwrap(), s);
        assert_eq!(s.time(s.videos[0].points[0]), Tick::from_seconds_f64(1.0));
    }

    #[test]
    fn a_file_that_is_not_a_session_or_is_newer_is_refused() {
        crate::language::choose(Some("en"));
        let e = Session::from_value(serde_json::json!({"theme": "Dark"})).unwrap_err();
        assert!(e.contains("not an MP4 Split N Join session"), "{e}");
        let mut newer = serde_json::to_value(sample()).unwrap();
        newer["format"] = serde_json::json!(FORMAT + 1);
        assert!(Session::from_value(newer).unwrap_err().contains("newer version"));
        let mut broken = serde_json::to_value(sample()).unwrap();
        broken["videos"] = serde_json::json!("none");
        assert!(Session::from_value(broken).unwrap_err().contains("can't be read"));
    }

    #[test]
    fn times_in_another_unit_are_converted() {
        let s = Session { ticks_per_second: 1000, ..sample() };
        assert_eq!(s.time(1500), Tick::from_seconds_f64(1.5));
    }

    #[test]
    fn a_video_not_where_it_was_saved_is_looked_for_beside_the_session_file() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("build").join("tmp").join("session-locate");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("match.mp4"), b"x").unwrap();
        let v = SavedVideo { path: dir.join("old").join("match.mp4"), ..sample().videos[0].clone() };
        assert_eq!(Session::locate(&v, Some(&dir)), Some(dir.join("match.mp4")));
        assert_eq!(Session::locate(&v, None), None, "the settings file's session is only looked for where it was");
        let here = SavedVideo { path: dir.join("match.mp4"), ..v };
        assert_eq!(Session::locate(&here, None), Some(dir.join("match.mp4")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
