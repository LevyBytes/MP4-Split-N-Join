//! Join mode: the joined video's playhead, stepping and playing across seams, its transport and
//! timeline under the picture, and Join Parts on the right.
//!
//! - `join_view/timeline.rs`: the transport and the timeline.
//! - `join_view/pane.rs`: Join Parts.
//! - `join_view/add.rs`: Add parts in Join Parts.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use egui::epaint::Shadow;
use egui::{Align, Align2, Color32, CursorIcon, Frame, Layout, Margin, Rect, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextureOptions, WidgetInfo, pos2, vec2};
use filmcraft_time::Tick;

use crate::app::{App, Drag, Job, JobKind, JoinPlaying, JoinView, Mode, NOTCH, detail_start, grouped, pane_head, pinching, size_text, span_length, span_narrower, span_text, span_wider, wheel_notches};
use crate::audio::Sound;
use crate::colours;
use crate::commands::{At, Command};
use crate::join::{Format, Piece};
use crate::look::{self, Button, Icon, Kind, Palette};
use crate::player::Picture;
use crate::settings::RateChoice;
use crate::split::{Clip, Progress};
use crate::split_view::{detail_head, keyframes, mark, ruler};
use crate::{language, t, timefmt};

mod add;
mod pane;
mod timeline;

/// No block on the join timeline is narrower than this.
const MIN_BLOCK: f32 = 88.0;
const MAX_ZOOM: f32 = 64.0;
/// Each zoom button press, each notch of the mouse wheel, and each step of a pinch.
pub(crate) const ZOOM_STEP: f32 = 1.5;
/// The next part's first frame is asked for this many seconds before its seam.
const PREPARE: f64 = 1.0;

impl App {
    fn jhours(&self) -> bool {
        timefmt::shows_hours(self.join.total())
    }

    /// A time in the joined video, as the time field shows it.
    pub(crate) fn jfmt(&self, t: Tick) -> String {
        timefmt::format(t, self.jhours())
    }

    /// Piece `i`'s video, by its place in the tabs.
    fn piece_video(&self, i: usize) -> Option<usize> {
        self.join.pieces.get(i).and_then(|p| self.index_of(p.video))
    }

    /// The video (by its place in the tabs) and start of the frame of piece `i` shown `off` into
    /// it in the joined video; at or past its end, its last frame.
    pub(crate) fn frame_in(&self, i: usize, off: Tick) -> Option<(usize, Tick)> {
        let piece = *self.join.pieces.get(i)?;
        let vi = self.index_of(piece.video)?;
        let tl = &self.videos[vi].movie.timeline;
        let mut f = tl.frame_start((piece.start + self.join.source(i, off.max(Tick::ZERO))).min(piece.end));
        if f >= piece.end && piece.end > piece.start {
            f = tl.frame_start(piece.end - Tick(1));
        }
        Some((vi, f))
    }

    /// The piece at the playhead: the one Move and Remove act on.
    pub(crate) fn selected(&self) -> Option<usize> {
        self.join.at(self.jpos).map(|(i, _)| i)
    }

    // ---- position and playback ----------------------------------------------------------------

    /// Go to joined time `t` (the frame shown there).
    pub(crate) fn jseek(&mut self, t: Tick) {
        let total = self.join.total();
        match self.join.at(t.clamp(Tick::ZERO, total)) {
            Some((i, off)) => self.jgo(i, off),
            None => {
                self.jpos = Tick::ZERO;
                self.time_text = self.jfmt(Tick::ZERO);
            }
        }
    }

    /// Go to piece `i`, `off` into it in the joined video.
    fn jgo(&mut self, i: usize, off: Tick) {
        let Some((vi, f)) = self.frame_in(i, off) else { return };
        let piece = self.join.pieces[i];
        self.jpos = self.join.start_of(i) + self.join.joined(i, (f - piece.start).max(Tick::ZERO));
        self.time_text = self.jfmt(self.jpos);
        if self.jplaying.is_some() {
            self.play_piece(i, f);
        } else {
            let v = &mut self.videos[vi];
            v.player.show(f);
            self.jview.asked = Some(v.number);
        }
    }

    /// One frame back or forward, across seams; pauses.
    pub(crate) fn jstep(&mut self, delta: i64) {
        self.pause();
        let Some((i, off)) = self.join.at(self.jpos) else { return };
        let Some((vi, f)) = self.frame_in(i, off) else { return };
        let piece = self.join.pieces[i];
        let next = self.videos[vi].movie.timeline.step(f, delta.signum());
        if delta > 0 {
            if next > f && next < piece.end {
                self.jgo(i, self.join.joined(i, next - piece.start));
            } else if i + 1 < self.join.len() {
                self.jgo(i + 1, Tick::ZERO);
            }
        } else if delta < 0 {
            if next < f && next >= piece.start {
                self.jgo(i, self.join.joined(i, next - piece.start));
            } else if i > 0 {
                self.jgo(i - 1, self.join.shown(i - 1));
            }
        }
    }

    /// [`App::scroll_playhead`] in Join mode: a tenth of what the joined video's detail strip shows
    /// a notch, at least a frame; pauses.
    pub(crate) fn scroll_join(&mut self, notches: i32) {
        self.pause();
        if self.join.is_empty() {
            return;
        }
        let total = self.join.total();
        let forward = notches < 0;
        let by = Tick(span_length(self.jview.span, total).0 / 10 * i64::from(notches.unsigned_abs()));
        let before = self.jpos;
        let target = if forward { before + by } else { before - by };
        self.jseek(target.clamp(Tick::ZERO, total));
        if (forward && self.jpos <= before) || (!forward && self.jpos >= before) {
            self.jstep(if forward { 1 } else { -1 });
        }
    }

    pub(crate) fn jnudge(&mut self, seconds: i64) {
        self.jseek(self.jpos + Tick::from_units(seconds, 1));
    }

    /// To the seam before or after the playhead: the start or the end when there is none that
    /// way. Pauses.
    pub(crate) fn jump_seam(&mut self, forward: bool) {
        self.pause();
        let seams: Vec<Tick> = (1..self.join.len()).map(|i| self.join.start_of(i)).collect();
        let target = if forward { seams.iter().copied().find(|&s| s > self.jpos).unwrap_or_else(|| self.join.total()) } else { seams.iter().rev().copied().find(|&s| s < self.jpos).unwrap_or(Tick::ZERO) };
        self.jseek(target);
    }

    pub(crate) fn toggle_join_play(&mut self) {
        if self.jplaying.is_some() {
            self.pause_join();
            return;
        }
        let Some((mut i, mut off)) = self.join.at(self.jpos) else { return };
        // at the last frame: play from the start
        let last = self.join.len() - 1;
        if let (Some((_, f)), Some((_, end))) = (self.frame_in(i, off), self.frame_in(last, self.join.shown(last)))
            && i == last
            && f >= end
        {
            (i, off) = (0, Tick::ZERO);
        }
        if let Some((_, f)) = self.frame_in(i, off) {
            self.play_piece(i, f);
        }
    }

    /// Play piece `i` from the frame that starts at `f`. A retimed part plays at its speed,
    /// without its sound, as the joined file will.
    fn play_piece(&mut self, i: usize, f: Tick) {
        let Some(vi) = self.piece_video(i) else { return };
        self.pause_join();
        let (speed, retimed) = (self.join.speed(i), self.join.retimed(i));
        let v = &mut self.videos[vi];
        let tl = v.movie.timeline.clone();
        let from = tl.frame_index(f).unwrap_or(0);
        let start = tl.frames[from];
        let sound = if retimed { None } else { Sound::start(&v.movie.source, start) };
        v.player.play(from, start);
        self.jview.asked = Some(v.number);
        self.jplaying = Some(JoinPlaying { speed, piece: i, sound, from: start, began: Instant::now(), prepared: false });
    }

    pub(crate) fn pause_join(&mut self) {
        if let Some(jp) = self.jplaying.take()
            && let Some(vi) = self.piece_video(jp.piece)
        {
            self.videos[vi].player.pause();
        }
    }

    fn show_picture(&mut self, ctx: &egui::Context, number: usize, picture: Picture) {
        self.jview.shown = Some((number, picture.time));
        match &mut self.jview.texture {
            Some(t) => t.set(picture.image, TextureOptions::LINEAR),
            None => self.jview.texture = Some(ctx.load_texture("joined", picture.image, TextureOptions::LINEAR)),
        }
    }

    /// Follow the clock while playing, on to the next part at each seam; take the answer to a seek
    /// otherwise.
    pub(crate) fn advance_join(&mut self, ctx: &egui::Context) {
        let Some((i, now, prepared, speed)) = self.jplaying.as_ref().map(|jp| (jp.piece, jp.sound.as_ref().map_or_else(|| jp.from + Tick::from_seconds_f64(jp.began.elapsed().as_secs_f64() * jp.speed), Sound::position), jp.prepared, jp.speed)) else {
            if let Some(n) = self.jview.asked
                && let Some(vi) = self.index_of(n)
                && let Some(picture) = self.videos[vi].player.take(None)
            {
                self.show_picture(ctx, n, picture);
            }
            return;
        };
        let (Some(piece), Some(vi)) = (self.join.pieces.get(i).copied(), self.piece_video(i)) else {
            self.jplaying = None;
            return;
        };
        ctx.request_repaint();
        if now >= piece.end || self.videos[vi].player.finished() {
            match self.frame_in(i + 1, Tick::ZERO) {
                Some((_, f)) => self.play_piece(i + 1, f),
                None => self.pause_join(),
            }
            return;
        }
        // ready the next part's first frame on its own decoder before its seam
        if !prepared
            && (piece.end - now).seconds() / speed.max(1e-3) < PREPARE
            && let Some(next) = self.join.pieces.get(i + 1).copied()
            && next.video != piece.video
            && let Some((ni, f)) = self.frame_in(i + 1, Tick::ZERO)
        {
            self.videos[ni].player.show(f);
            if let Some(jp) = &mut self.jplaying {
                jp.prepared = true;
            }
        }
        let v = &mut self.videos[vi];
        v.player.set_now(now);
        let number = v.number;
        if let Some(picture) = v.player.take(Some(now))
            && picture.time < piece.end
        {
            self.jpos = self.join.start_of(i) + self.join.joined(i, (picture.time - piece.start).max(Tick::ZERO));
            self.time_text = self.jfmt(self.jpos);
            self.show_picture(ctx, number, picture);
        }
    }

    // ---- changing the join ------------------------------------------------------------------

    pub(crate) fn add_piece(&mut self, piece: Piece) {
        if self.job.is_some() {
            return;
        }
        let first = self.join.is_empty();
        self.join.add(piece);
        if first {
            self.jgo(0, Tick::ZERO);
        }
    }

    /// Move piece `from` into gap `gap` (0 before the first, `len` after the last); the playhead
    /// stays on the part it was on.
    pub(crate) fn move_piece(&mut self, from: usize, gap: usize) {
        if self.job.is_some() {
            return;
        }
        self.pause();
        let at = self.join.at(self.jpos);
        let to = self.join.move_to(from, gap);
        if let Some((s, off)) = at {
            let s = if s == from {
                to
            } else {
                let s = s - usize::from(from < s);
                s + usize::from(to <= s)
            };
            self.jgo(s, off);
        }
    }

    /// The part at the playhead one place later or earlier (join.move).
    pub(crate) fn move_selected(&mut self, later: bool) {
        let Some(i) = self.selected() else { return };
        // places from 1: it is at i + 1
        let to = if later { i + 2 } else { i };
        if (1..=self.join.len()).contains(&to) {
            self.press(Command::JoinMove { from: i + 1, to });
        }
    }

    pub(crate) fn remove_piece(&mut self, i: usize) {
        if self.job.is_some() {
            return;
        }
        self.pause();
        let at = self.join.at(self.jpos);
        if self.join.remove(i).is_none() {
            return;
        }
        if self.join.is_empty() {
            self.jseek(Tick::ZERO);
            self.jview.shown = None;
            return;
        }
        match at {
            Some((s, off)) if s != i => self.jgo(if s > i { s - 1 } else { s }, off),
            _ => self.jgo(i.min(self.join.len() - 1), Tick::ZERO),
        }
    }

    // ---- matching and export ----------------------------------------------------------------

    /// Why each piece does not join the others, a sentence naming it (`None` when it does). The
    /// others are the format most pieces share (the first piece's on a tie).
    pub(crate) fn join_mismatches(&self) -> Vec<Option<String>> {
        let formats: Vec<Option<&Format>> = self.join.pieces.iter().map(|p| self.index_of(p.video).map(|i| &self.videos[i].movie.format)).collect();
        let Some(reference) = reference(&formats) else { return vec![None; formats.len()] };
        formats.iter().zip(&self.join.pieces).map(|(f, p)| f.and_then(|f| f.mismatch(reference, &colours::name(p.video, p.part)))).collect()
    }

    /// The video the joined file is named after: the first piece's, or the one shown.
    fn join_source(&self) -> Option<&crate::video::Video> {
        self.join.pieces.first().and_then(|p| self.index_of(p.video)).map(|i| &self.videos[i]).or_else(|| self.video())
    }

    pub(crate) fn join_folder(&self) -> Option<PathBuf> {
        self.output_folder(self.join_source())
    }

    /// The file Export writes: `<first video's name>-joined`, then `-joined-02` and on, the first
    /// that is not there yet.
    pub(crate) fn join_file(&self) -> PathBuf {
        let (stem, ext) = self.join_source().map_or_else(|| ("video".to_owned(), "mp4".to_owned()), crate::video::Video::stem_and_ext);
        joined_path(&self.join_folder().unwrap_or_default(), &stem, &ext)
    }

    /// Start writing the join to `out` (export.join checked it can).
    pub(crate) fn start_join(&mut self, out: PathBuf) -> Result<(), String> {
        self.pause();
        let mut clips = Vec::new();
        for p in &self.join.pieces {
            let i = self.index_of(p.video).ok_or_else(|| format!("V{} is not open", p.video))?;
            let v = &self.videos[i];
            clips.push(Clip { input: v.path().to_path_buf(), start: p.start, end: (p.end < v.duration()).then_some(p.end) });
        }
        let folder = out.parent().map(Path::to_path_buf).unwrap_or_default();
        let progress = Arc::new(Progress::default());
        let thread = {
            let (progress, out) = (progress.clone(), out.clone());
            let frame = self.join.frame;
            std::thread::Builder::new().name("join".into()).spawn(move || crate::split::join_at(&clips, &out, frame, &progress)).map_err(|e| e.to_string())?
        };
        self.status = None;
        self.job = Some(Job { kind: JobKind::Join, video: None, progress, thread: Some(thread), began: Instant::now(), files: vec![out], folder });
        Ok(())
    }

    /// The joined video's frame number at the playhead, from 1.
    pub(crate) fn joined_frame(&self) -> usize {
        let Some((i, off)) = self.join.at(self.jpos) else { return 0 };
        let count = |p: &Piece, end: Tick| self.index_of(p.video).map_or(0, |vi| self.videos[vi].frames_between(p.start, end));
        self.join.pieces[..i].iter().map(|p| count(p, p.end)).sum::<usize>() + count(&self.join.pieces[i], self.join.pieces[i].start + self.join.source(i, off)) + 1
    }
}

/// `2`, `0.5` or `1.25`: how many times faster a retimed part plays.
fn speed_number(speed: f64) -> String {
    let t = format!("{speed:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The format most of `formats` share; the first one's on a tie.
fn reference<'a>(formats: &[Option<&'a Format>]) -> Option<&'a Format> {
    let mut best: Option<(&Format, usize)> = None;
    for f in formats.iter().flatten() {
        let n = formats.iter().flatten().filter(|g| f.joins(g)).count();
        if best.is_none_or(|(_, m)| n > m) {
            best = Some((f, n));
        }
    }
    best.map(|(f, _)| f)
}

/// `<stem>-joined.<ext>` in `folder`, or `-joined-02` and on when that is taken.
fn joined_path(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    let at = |n: usize| folder.join(if n == 1 { format!("{stem}-joined.{ext}") } else { format!("{stem}-joined-{n:02}.{ext}") });
    (1..10_000).map(at).find(|f| !crate::files::exists(f)).unwrap_or_else(|| at(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_files_take_the_first_free_name() {
        // under build\, where Cargo writes (git ignored)
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("build").join("unit-joined-names");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(joined_path(&dir, "trip", "mp4"), dir.join("trip-joined.mp4"));
        std::fs::write(dir.join("trip-joined.mp4"), b"").unwrap();
        assert_eq!(joined_path(&dir, "trip", "mp4"), dir.join("trip-joined-02.mp4"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
