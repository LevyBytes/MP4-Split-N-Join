//! The editing session: what is saved of it, opening a saved one, and keeping the settings file's
//! copy current while Remember settings is on.

use super::*;
use crate::join::Piece;
use crate::session::{SavedMode, SavedPiece, SavedVideo, Session};

/// A change is saved once nothing more has changed for this long, and at close.
const SETTLE: Duration = Duration::from_secs(1);

/// What opening a session did: the videos opened, those left out and why, and the join's parts.
#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    /// The numbers the videos opened with, in tab order.
    pub videos: Vec<usize>,
    /// Not where they were saved, nor beside the session file.
    pub not_found: Vec<PathBuf>,
    /// Another size or length than when saved, or no longer a video the program opens.
    pub changed: Vec<PathBuf>,
    pub joined: usize,
    /// Parts of the join whose video was left out.
    pub left_out: usize,
}

impl Restored {
    /// What it did, as agents are told.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({"videos": self.videos, "not_found": self.not_found, "changed": self.changed, "join": self.joined, "join_left_out": self.left_out})
    }

    /// What was left out, in the window's language; `None` when nothing was.
    pub fn problems(&self) -> Option<String> {
        let name = |p: &PathBuf| p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned());
        let mut lines: Vec<String> = self.not_found.iter().map(|p| t!("session-not-found", name = name(p))).collect();
        lines.extend(self.changed.iter().map(|p| t!("session-changed", name = name(p))));
        if self.left_out > 0 {
            lines.push(t!("session-join-left-out", count = self.left_out));
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

impl App {
    /// The session as it is now; `None` while no video is open.
    pub(crate) fn session(&self) -> Option<Session> {
        if self.videos.is_empty() {
            return None;
        }
        let videos = self
            .videos
            .iter()
            .map(|v| {
                let mut skipped: Vec<i64> = v.skipped.iter().copied().collect();
                skipped.sort_unstable();
                SavedVideo { path: v.path().to_path_buf(), bytes: v.bytes, duration: v.duration().0, points: v.points.iter().map(|p| p.0).collect(), skipped, playhead: v.pos.0 }
            })
            .collect();
        let join = self.join.pieces.iter().filter_map(|p| Some(SavedPiece { video: self.index_of(p.video)? + 1, part: p.part, start: p.start.0, end: p.end.0 })).collect();
        let mode = match self.mode {
            Mode::Split => SavedMode::Split,
            Mode::Join => SavedMode::Join,
        };
        Some(Session { shown: self.active.min(self.videos.len() - 1) + 1, mode, join, join_playhead: self.jpos.0, ..Session::new(videos) })
    }

    /// The session less its playheads: what a save waits on, as playing moves them every frame.
    fn session_key(&self) -> Option<Session> {
        self.session().map(|mut s| {
            s.join_playhead = 0;
            s.videos.iter_mut().for_each(|v| v.playhead = 0);
            s
        })
    }

    /// Open `s` in place of the open videos and the join. A video is looked for where it was
    /// saved, then by name in `beside` (the session file's folder); one not found, or not the file
    /// it was (another size or length), is left out, with its parts of the join.
    pub(crate) fn restore(&mut self, s: &Session, beside: Option<&Path>) -> Restored {
        self.pause();
        self.videos.clear();
        self.join.pieces.clear();
        self.active = 0;
        self.mode = Mode::Split;
        self.jpos = Tick::ZERO;
        self.jview.shown = None;
        let mut out = Restored::default();
        let numbers: Vec<Option<usize>> = s.videos.iter().map(|saved| self.restore_video(s, saved, beside, &mut out)).collect();
        out.videos = numbers.iter().flatten().copied().collect();
        for p in &s.join {
            let Some(&Some(number)) = numbers.get(p.video.wrapping_sub(1)) else {
                out.left_out += 1;
                continue;
            };
            let Some(v) = self.index_of(number).map(|i| &self.videos[i]) else { continue };
            let (start, end) = (s.time(p.start).clamp(Tick::ZERO, v.duration()), s.time(p.end).clamp(Tick::ZERO, v.duration()));
            if start >= end {
                out.left_out += 1;
                continue;
            }
            self.join.add(Piece { video: number, part: p.part.max(1), start, end, frame: v.movie.timeline.frame_length() });
            out.joined += 1;
        }
        self.follow_join_rate();
        if self.videos.is_empty() {
            self.active = 0;
            self.title();
        } else {
            let shown = numbers.get(s.shown.wrapping_sub(1)).copied().flatten().and_then(|n| self.index_of(n)).unwrap_or(0);
            self.activate(shown);
            if s.mode == SavedMode::Join && !self.join.is_empty() {
                self.set_mode(Mode::Join);
                self.jseek(s.time(s.join_playhead).clamp(Tick::ZERO, self.join.total()));
            }
        }
        self.session_saved = self.session_key();
        out
    }

    /// Open the session file at `path` in place of the open videos and the join (session.import).
    pub(crate) fn import_session(&mut self, path: &Path) -> Result<Restored, String> {
        let s = Session::read(path)?;
        Ok(self.restore(&s, path.parent()))
    }

    /// Open one saved video with its split points, skipped parts and playhead; its number.
    fn restore_video(&mut self, s: &Session, saved: &SavedVideo, beside: Option<&Path>, out: &mut Restored) -> Option<usize> {
        let Some(path) = Session::locate(saved, beside) else {
            out.not_found.push(saved.path.clone());
            return None;
        };
        let same_size = crate::files::len(&path).is_ok_and(|len| len == saved.bytes);
        let Some(number) = same_size.then(|| self.open_video(&path).ok()).flatten() else {
            out.changed.push(path);
            return None;
        };
        let i = self.index_of(number)?;
        let v = &mut self.videos[i];
        let duration = v.duration();
        // a length within a frame of the saved one is the same file, read the same way
        if (duration - s.time(saved.duration)).0.unsigned_abs() > v.movie.timeline.frame_length().0.unsigned_abs() {
            self.videos.remove(i);
            out.changed.push(path);
            return None;
        }
        let mut points: Vec<Tick> = saved.points.iter().map(|&p| s.time(p)).filter(|&p| p > Tick::ZERO && p < duration).collect();
        points.sort_unstable();
        points.dedup();
        v.skipped = saved.skipped.iter().map(|&e| s.time(e)).filter(|e| *e == duration || points.contains(e)).map(|e| e.0).collect();
        v.points = points;
        v.pos = v.snap(s.time(saved.playhead), false);
        Some(number)
    }

    /// Keep the settings file's session current while Remember settings is on: saved once nothing
    /// has changed for a moment, so a crash loses at most that moment.
    pub(super) fn keep_session(&mut self, ctx: &egui::Context) {
        if self.settings.no_save || !self.settings.remember {
            return;
        }
        let key = self.session_key();
        if key != self.session_saved {
            self.session_saved = key;
            self.session_changed = Some(Instant::now());
        }
        if let Some(at) = self.session_changed {
            let left = SETTLE.saturating_sub(at.elapsed());
            if left.is_zero() {
                self.session_changed = None;
                self.save_settings();
            } else {
                ctx.request_repaint_after(left);
            }
        }
    }

    /// Save the settings, with the window's place and the session as they are now (only while
    /// Remember settings is on).
    pub(crate) fn save_settings(&mut self) {
        self.settings.window = self.place;
        self.settings.session = self.session();
        self.settings.save();
    }

    /// Open the session the settings file kept, at start; a message says what was left out.
    pub(super) fn reopen_session(&mut self) {
        if !self.settings.remember {
            return;
        }
        if let Some(s) = self.settings.session.clone() {
            let restored = self.restore(&s, None);
            self.report_restored(&restored);
        }
    }

    /// A message for what opening a session left out, if anything.
    pub(super) fn report_restored(&mut self, restored: &Restored) {
        if let Some(text) = restored.problems() {
            self.dialog = Dialog::Message { title: t!("session-incomplete"), text };
        }
    }

    /// ⋯ ▸ Export session…: a file chosen in the system's dialog, which asks before replacing one.
    pub(super) fn export_session_dialog(&mut self) {
        let stem = self.videos.first().map(|v| v.stem_and_ext().0).unwrap_or_default();
        let start = self.videos.first().and_then(|v| v.path().parent()).map(Path::to_path_buf);
        self.pick(Pick::SessionSave, &format!("{}.json", t!("session-file", name = stem)), start);
    }

    /// ⋯ ▸ Import session…: a session file chosen in the system's dialog, opened in place of the
    /// open videos after asking.
    pub(super) fn import_session_dialog(&mut self) {
        self.pick(Pick::SessionOpen, "", self.settings.last_dir.clone());
    }

    /// The session file at `path`, chosen and agreed to, opened in place of the open videos.
    pub(super) fn import_chosen(&mut self, path: &Path) {
        let imported = match self.why_not("session.import") {
            Some(why) => Err(why),
            None => self.import_session(path),
        };
        match imported {
            Ok(restored) => self.report_restored(&restored),
            Err(e) => self.dialog = Dialog::Message { title: t!("session-import-failed"), text: e },
        }
    }
}
