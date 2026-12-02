//! One open video: a tab of its own, with its split points, Keep and Skip choices, playhead and
//! picture, kept as they were while another tab is shown.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use egui::TextureHandle;
use filmcraft_time::Tick;

use crate::player::{Movie, Player};
use crate::split::part_file_name;
use crate::timefmt;

/// One part of a video, between two split points (or an end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub start: Tick,
    pub end: Tick,
    pub kept: bool,
}

pub struct Video {
    /// V1, V2, … in the order videos were opened; never reused while the program runs.
    pub number: usize,
    pub movie: Movie,
    /// Size of the file.
    pub bytes: u64,
    /// Times show hours (the file is an hour or longer).
    pub hours: bool,
    pub player: Player,
    pub texture: Option<TextureHandle>,
    /// Start of the frame at the play position.
    pub pos: Tick,
    /// Split points, ascending.
    pub points: Vec<Tick>,
    /// Parts left out, by their end.
    pub skipped: HashSet<i64>,
    /// The part the list last scrolled to (it follows the play position).
    pub scrolled_to: Option<usize>,
    /// How much the detail strip shows: a step of `app::SPANS`, or `app::WHOLE`.
    pub span: usize,
}

impl Video {
    pub fn open(path: &Path, number: usize, ctx: &egui::Context) -> Result<Video, String> {
        let movie = Movie::open(path)?;
        let bytes = std::fs::metadata(path).map_or(0, |m| m.len());
        let hours = timefmt::shows_hours(movie.timeline.duration);
        let player = Player::new(&movie, ctx.clone());
        let pos = movie.timeline.frames.first().copied().unwrap_or(Tick::ZERO);
        Ok(Video { number, movie, bytes, hours, player, texture: None, pos, points: Vec::new(), skipped: HashSet::new(), scrolled_to: None, span: crate::app::FIRST_SPAN })
    }

    pub fn path(&self) -> &Path {
        &self.movie.path
    }

    pub fn name(&self) -> String {
        self.movie.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    pub fn fmt(&self, t: Tick) -> String {
        timefmt::format(t, self.hours)
    }

    pub fn duration(&self) -> Tick {
        self.movie.timeline.duration
    }

    /// Frames per second as people say it: `60`, `29.97`.
    pub fn fps_text(&self) -> String {
        crate::join::fps_text(self.movie.format.fps)
    }

    /// `1920 × 1080 · 60 fps · 14:48.250 · 8.2 GB`, in the window's language.
    pub fn facts(&self) -> String {
        let m = &self.movie;
        crate::t!("video-facts", width = m.width, height = m.height, rate = self.fps_text(), length = self.fmt(self.duration()), size = crate::app::size_text(self.bytes))
    }

    /// The name without its extension, and the extension (`mp4` when it has none usable).
    pub fn stem_and_ext(&self) -> (String, String) {
        let path = &self.movie.path;
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "video".into());
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).filter(|e| !e.is_empty() && e.len() <= 5).unwrap_or_else(|| "mp4".into());
        (stem, ext)
    }

    /// The parts as the Split list shows them (empty until the first split point).
    pub fn rows(&self) -> Vec<Row> {
        if self.points.is_empty() {
            return Vec::new();
        }
        let mut rows = Vec::with_capacity(self.points.len() + 1);
        let mut start = Tick::ZERO;
        for &end in self.points.iter().chain(std::iter::once(&self.movie.timeline.duration)) {
            rows.push(Row { start, end, kept: !self.skipped.contains(&end.0) });
            start = end;
        }
        rows
    }

    /// The numbered parts Join offers: the rows, or the whole video as part 1 when it has no split
    /// points.
    pub fn parts(&self) -> Vec<Row> {
        let rows = self.rows();
        if rows.is_empty() { vec![Row { start: Tick::ZERO, end: self.duration(), kept: true }] } else { rows }
    }

    /// The part the playhead is in.
    pub fn current_part(&self, rows: &[Row]) -> Option<usize> {
        rows.iter().position(|r| self.pos >= r.start && self.pos < r.end).or_else(|| rows.len().checked_sub(1))
    }

    /// The frame shown at `t` (the keyframe at or before it when cutting at keyframes).
    pub fn snap(&self, t: Tick, key_frames_only: bool) -> Tick {
        let tl = &self.movie.timeline;
        let t = t.clamp(Tick::ZERO, tl.duration);
        if key_frames_only { tl.keyframe_at_or_before(t) } else { tl.frame_start(t) }
    }

    /// The files the kept parts become, by part, in `folder`.
    pub fn planned(&self, rows: &[Row], folder: &Path) -> Vec<Option<PathBuf>> {
        let (stem, ext) = self.stem_and_ext();
        let mut n = 0;
        rows.iter()
            .map(|r| {
                r.kept.then(|| {
                    n += 1;
                    folder.join(part_file_name(&stem, n, &ext))
                })
            })
            .collect()
    }

    /// How many frames start in `[start, end)`.
    pub fn frames_between(&self, start: Tick, end: Tick) -> usize {
        let f = &self.movie.timeline.frames;
        f.partition_point(|&x| x < end) - f.partition_point(|&x| x < start)
    }
}
