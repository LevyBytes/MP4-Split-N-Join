//! Where each track, video frame and keyframe of an MP4 sits on the timeline the player shows.
//!
//! The player is FilmCraft's `Mp4Source`, whose media time is the presentation time
//! `pts + edit offset`; a video track with B-frames and no edit list is moved back so its first
//! picture is at zero, together with the audio. The same rule is applied here, so a split point
//! taken from the picture on screen cuts exactly there. A track with several edit list entries (a
//! joined video) places each entry's stretch of the media by its own offset ([`crate::edits`]).

use filmcraft_isobmff::{Mp4File, Track, TrackKind};
use filmcraft_time::Tick;

use crate::edits::{stretch_of, stretches};

/// A track that a part copies, and its place on the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackTime {
    /// Index into `Mp4File::tracks`.
    pub index: usize,
    pub kind: TrackKind,
    /// Presentation time in the track's timescale is `pts + offset`.
    pub offset: i64,
    pub timescale: u32,
    /// The media a part may show (track units, end exclusive): all of it, or one edit list
    /// entry's stretch in a joined video.
    pub from: i64,
    pub to: i64,
}

/// A track with samples, a sample description and a timescale; other tracks are not copied.
pub fn playable(t: &Track) -> bool {
    matches!(t.kind, TrackKind::Video | TrackKind::Audio) && !t.samples.is_empty() && !t.entries.is_empty() && t.timescale > 0
}

/// Every audio and video track of `file`, in file order, with its timeline offset.
pub fn track_times(file: &Mp4File) -> Vec<TrackTime> {
    let mut times: Vec<TrackTime> = file.tracks.iter().enumerate().filter(|(_, t)| playable(t)).map(|(index, t)| TrackTime { index, kind: t.kind, offset: t.edit_offset, timescale: t.timescale, from: i64::MIN, to: i64::MAX }).collect();
    rebase_unedited_video(file, &mut times);
    times
}

/// A stretch of a part with each track's place in it. A part of an ordinary file is one piece; a
/// part of a joined video has one for each joined part it covers, since each has its own offset.
#[derive(Clone, Debug)]
pub struct Piece {
    pub start: Tick,
    /// `None`: to the end of the file.
    pub end: Option<Tick>,
    pub tracks: Vec<TrackTime>,
}

/// The pieces of the part `[start, end)` of `file` (`end` `None`: to the end), in order.
pub fn pieces(file: &Mp4File, start: Tick, end: Option<Tick>) -> Vec<Piece> {
    let tracks = track_times(file);
    let Some(video) = tracks.iter().find(|t| t.kind == TrackKind::Video).and_then(|v| stretches(file, &file.tracks[v.index])) else {
        return vec![Piece { start, end, tracks }];
    };
    // the picture's stretches cut the presentation; every track shows its own stretch in each
    let mut out = Vec::new();
    for (k, v) in video.iter().enumerate() {
        let lo = if k == 0 { Tick::ZERO } else { v.start };
        let hi = video.get(k + 1).map(|n| n.start);
        let a = start.max(lo);
        let b = match (end, hi) {
            (Some(e), Some(h)) => Some(e.min(h)),
            (e, None) => e,
            (None, h) => h,
        };
        if b.is_some_and(|b| a >= b) {
            continue;
        }
        out.push(Piece { start: a, end: b, tracks: tracks.iter().map(|t| place(file, t, lo, hi)).collect() });
    }
    out
}

/// Track `t` in the piece `[lo, hi)`: placed by its edit list entry there, or as it is when it has
/// only one; an entry may start a little after the picture's (sound that starts later).
fn place(file: &Mp4File, t: &TrackTime, lo: Tick, hi: Option<Tick>) -> TrackTime {
    let Some(st) = stretches(file, &file.tracks[t.index]) else { return *t };
    let inside = |s: &&crate::edits::Stretch| s.start >= lo && hi.is_none_or(|h| s.start < h);
    match st.iter().find(inside).or_else(|| st.iter().find(|s| s.start < lo && s.end > lo)) {
        Some(s) => TrackTime { offset: s.offset(t.timescale), from: s.from, to: s.to, ..*t },
        // nothing of this track in the piece
        None => TrackTime { from: 0, to: 0, ..*t },
    }
}

/// The player starts a video track without an edit list at its first picture (a B-frame stream's
/// first picture otherwise sits at its composition delay); every other track moves back with it.
fn rebase_unedited_video(file: &Mp4File, times: &mut [TrackTime]) {
    let Some(vi) = times.iter().position(|t| t.kind == TrackKind::Video) else { return };
    let v = times[vi];
    let track = &file.tracks[v.index];
    if !track.edits.is_empty() {
        return;
    }
    let Some(first) = track.samples.iter().map(|s| s.pts).min().map(|p| p.saturating_add(v.offset)).filter(|&p| p > 0) else { return };
    let vts = i64::from(v.timescale);
    let video_start = Tick::from_rational(first, 1, vts);
    // an audio track starts at its offset (a negative one only hides priming before zero)
    let shift = times.iter().filter(|t| t.kind == TrackKind::Audio).fold(video_start, |m, a| m.min(Tick::from_rational(a.offset.max(0), 1, i64::from(a.timescale))));
    if shift <= Tick::ZERO {
        return;
    }
    for (i, t) in times.iter_mut().enumerate() {
        let units = if i == vi && shift == video_start { first } else { shift.to_rational_round(1, i64::from(t.timescale)) };
        t.offset = t.offset.saturating_sub(units);
    }
}

/// The frames of a file's video track on the player's timeline.
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    /// Presentation start of every video frame, ascending.
    pub frames: Vec<Tick>,
    /// Starts of the keyframes: a part that begins there needs no hidden lead-in.
    pub keyframes: Vec<Tick>,
    /// How long the movie plays.
    pub duration: Tick,
}

impl Timeline {
    /// The timeline of `file`'s first video track; `duration` is the player's.
    pub fn new(file: &Mp4File, duration: Tick) -> Timeline {
        let times = track_times(file);
        let Some(v) = times.iter().find(|t| t.kind == TrackKind::Video) else {
            return Timeline { duration, ..Timeline::default() };
        };
        let track = &file.tracks[v.index];
        let ts = i64::from(v.timescale);
        let at = |pts: i64| Tick::from_rational(pts.saturating_add(v.offset), 1, ts);
        // Without an edit list nothing hides the last pictures, even when they run past the
        // player's duration (video that starts after the audio).
        let duration = if track.edits.is_empty() {
            let end = track.samples.iter().map(|s| at(s.pts.saturating_add(i64::from(s.duration)))).max().unwrap_or(duration);
            duration.max(end)
        } else {
            duration
        };
        // each picture's start and whether it is a keyframe; with several edit list entries only
        // the pictures they show, each placed by its own entry
        let placed: Vec<(Tick, bool)> = match stretches(file, track) {
            Some(st) => track.samples.iter().filter_map(|s| stretch_of(&st, s.pts).map(|x| (x.start + Tick::from_rational(s.pts - x.from, 1, ts), s.is_sync))).collect(),
            None => track.samples.iter().map(|s| (at(s.pts), s.is_sync)).collect(),
        };
        let shown = |t: &Tick| *t >= Tick::ZERO && *t < duration;
        let mut frames: Vec<Tick> = placed.iter().map(|p| p.0).filter(shown).collect();
        frames.sort_unstable();
        frames.dedup();
        let mut keyframes: Vec<Tick> = placed.iter().filter(|p| p.1).map(|p| p.0).filter(shown).collect();
        keyframes.sort_unstable();
        keyframes.dedup();
        if keyframes.first().is_none_or(|&k| Some(&k) != frames.first()) {
            // the first picture always starts a part cleanly (the file starts there)
            if let Some(&f) = frames.first() {
                keyframes.insert(0, f);
            }
        }
        Timeline { frames, keyframes, duration }
    }

    /// Index of the frame shown at `t` (the first frame before the first picture).
    pub fn frame_index(&self, t: Tick) -> Option<usize> {
        if self.frames.is_empty() {
            return None;
        }
        Some(self.frames.partition_point(|&f| f <= t).saturating_sub(1))
    }

    /// Start of the frame shown at `t`.
    pub fn frame_start(&self, t: Tick) -> Tick {
        self.frame_index(t).map_or(t, |i| self.frames[i])
    }

    /// Start of the frame `delta` frames from the one shown at `t`, clamped to the movie.
    pub fn step(&self, t: Tick, delta: i64) -> Tick {
        let Some(i) = self.frame_index(t) else { return t };
        let j = (i as i64 + delta).clamp(0, self.frames.len() as i64 - 1) as usize;
        self.frames[j]
    }

    /// Start of the keyframe at or before `t` (the first picture before any keyframe).
    pub fn keyframe_at_or_before(&self, t: Tick) -> Tick {
        let k = self.keyframes.partition_point(|&f| f <= t);
        self.keyframes.get(k.saturating_sub(1)).copied().unwrap_or(t)
    }

    /// Start of the keyframe `delta` keyframes from the one at or before `t`.
    pub fn step_keyframe(&self, t: Tick, delta: i64) -> Tick {
        if self.keyframes.is_empty() {
            return t;
        }
        let i = self.keyframes.partition_point(|&f| f <= t).saturating_sub(1);
        let j = (i as i64 + delta).clamp(0, self.keyframes.len() as i64 - 1) as usize;
        self.keyframes[j]
    }

    /// A time well inside the frame that starts at `start`, to ask the decoder for that frame
    /// without depending on how either side rounds the frame's own start.
    pub fn request_time(&self, start: Tick) -> Tick {
        let Some(i) = self.frame_index(start) else { return start };
        let begin = self.frames[i];
        let end = self.frames.get(i + 1).copied().unwrap_or(self.duration).max(begin);
        begin + (end - begin) / 2
    }

    /// The nominal length of one frame (for stepping a file without video).
    pub fn frame_length(&self) -> Tick {
        match (self.frames.first(), self.frames.len()) {
            (Some(&first), n) if n > 1 => (self.frames[n - 1] - first) / (n as i64 - 1),
            _ => Tick::from_rational(1, 1, 25),
        }
    }
}
