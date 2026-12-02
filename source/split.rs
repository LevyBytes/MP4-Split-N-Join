//! Write parts of an MP4 without re-encoding.
//!
//! Every audio and video track is copied sample for sample. A part that starts between
//! keyframes is copied from the keyframe before its start, and an edit list makes players start
//! it at the exact frame (players that ignore edit lists show those lead-in frames too). With
//! "split on key frames only" the split points sit on keyframes and there is no lead-in. Audio
//! keeps one packet of decoder pre-roll before the start, which the edit list hides likewise.
//! The finished file has its index (`moov`) in front, so it can start playing while it downloads.
//!
//! [`join`] writes parts of one or more files one after another into one file, copied the same
//! way: each part's samples follow the last part's, and each part has its own edit list entry, so
//! it starts on its exact frame there too. ffmpeg, and the browsers and players built on it, time
//! each entry from the first sample in decode order that it shows; each part's composition offsets
//! are raised so that reading gives the same times as the edit list's.
//!
//! A part of a joined video is copied piece by piece, one for each joined part it covers
//! ([`crate::timeline::pieces`]), and written as a join of those pieces.
//!
//! [`join_at`] joins parts recorded at different frame rates at one rate: every frame is copied,
//! and the times of a part recorded at another rate are scaled so its frames follow one another at
//! the joined rate (it plays faster or slower). Its sound cannot change speed without re-encoding
//! and is left out: silent AAC frames fill its time, so the sound after it stays in step in
//! players that close gaps in a sound track. The H.264 header says the joined rate
//! ([`crate::h264`]).
//!
//! `split/joined.rs`: [`join`] and [`join_at`].

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use filmcraft_isobmff::{Brand, ByteSource, CodecConfig, Edit, Mp4File, Mp4Writer, Sample, TrackConfig, TrackKind, WriteSample, WriterOptions};
use filmcraft_time::Tick;

use crate::join::{rate_of, same_entry, same_entry_but_rate, same_rate};
use crate::t;
use crate::timeline::{TrackTime, pieces, track_times};

mod joined;

use joined::write_join;
pub use joined::{Clip, join, join_at};

/// An input of a join, opened once however many of its parts are joined (a part being split
/// that crosses a seam of a joined video is written as a join of its pieces).
struct Input {
    path: PathBuf,
    src: File,
    file: Mp4File,
    tracks: Vec<TrackTime>,
}

/// Normal playback speed in an edit (16.16 fixed point).
const RATE_1: i32 = 0x1_0000;

/// One part to write.
#[derive(Clone, Debug)]
pub struct Part {
    pub start: Tick,
    /// `None`: to the end of the file.
    pub end: Option<Tick>,
    pub path: PathBuf,
}

/// The file name of the `number`th written part (from 1): `name-01.mp4`, `name-02.mp4`, …
pub fn part_file_name(stem: &str, number: usize, ext: &str) -> String {
    format!("{stem}-{number:02}.{ext}")
}

/// Shared between the splitting thread and the window that shows its progress.
#[derive(Debug, Default)]
pub struct Progress {
    /// Bytes of samples copied so far, out of `total`.
    pub done: AtomicU64,
    pub total: AtomicU64,
    /// Set to stop; the part being written is deleted.
    pub cancel: AtomicBool,
    /// The file being written.
    pub current: Mutex<PathBuf>,
}

impl Progress {
    pub fn fraction(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 { 0.0 } else { (self.done.load(Ordering::Relaxed) as f64 / total as f64) as f32 }
    }
}

/// Why splitting stopped.
#[derive(Debug, PartialEq, Eq)]
pub enum SplitError {
    Cancelled,
    Failed(String),
}

impl std::fmt::Display for SplitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SplitError::Cancelled => f.write_str("Cancelled"),
            SplitError::Failed(e) => f.write_str(e),
        }
    }
}

fn failed(e: impl std::fmt::Display) -> SplitError {
    SplitError::Failed(e.to_string())
}

/// Write each of `parts` from `input`, in order.
pub fn split(input: &Path, parts: &[Part], progress: &Progress) -> Result<(), SplitError> {
    let src = File::open(input).map_err(|e| failed(format!("{}: {e}", input.display())))?;
    let file = filmcraft_isobmff::open(&src).map_err(|e| failed(format!("{}: {e}", input.display())))?;
    let tracks = track_times(&file);
    if tracks.is_empty() {
        return Err(failed(t!("error-nothing-to-copy")));
    }
    let input_id = std::fs::canonicalize(input).ok();
    let x = Input { path: input.to_path_buf(), src, file, tracks };
    let mut plans = Vec::with_capacity(parts.len());
    for part in parts {
        if input_id.is_some() && std::fs::canonicalize(&part.path).ok() == input_id {
            return Err(failed(format!("{} is the file being split.", part.path.display())));
        }
        let plan = plan_pieces(&x.file, part.start, part.end);
        if plan.is_empty() {
            return Err(failed(format!("{}: the part is empty.", part.path.display())));
        }
        plans.push(plan);
    }
    let total: u64 = plans.iter().flatten().flatten().flatten().map(|p| p.bytes(&x.file)).sum();
    progress.total.store(total, Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    let brand = if x.file.is_quicktime { Brand::Mov } else { Brand::Mp4 };
    for (part, plan) in parts.iter().zip(&plans) {
        if let Ok(mut current) = progress.current.lock() {
            current.clone_from(&part.path);
        }
        let out = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&part.path).map_err(|e| failed(format!("{}: {e}", part.path.display())))?;
        // a part of a joined video that crosses a seam is written as a join of its pieces
        let result = match plan.as_slice() {
            [one] => write_part(&x.src, &x.file, &one.iter().flatten().copied().collect::<Vec<_>>(), BufFile::new(out), brand, progress),
            _ => write_join(std::slice::from_ref(&x), &vec![0; plan.len()], plan, BufFile::new(out), brand, progress),
        };
        if result.is_err() {
            let _ = std::fs::remove_file(&part.path);
        }
        result.map_err(|e| match e {
            SplitError::Failed(m) => SplitError::Failed(format!("{}: {m}", part.path.display())),
            e => e,
        })?;
    }
    Ok(())
}

/// What one track contributes to one part.
#[derive(Clone, Copy, Debug)]
struct TrackPlan {
    time: TrackTime,
    /// Samples `first..=last` (decode order) are copied.
    first: usize,
    last: usize,
    /// The new media time (track units, first copied sample's dts = 0) shown at the part's start.
    media_time: i64,
    /// How long the track plays in the part (track units).
    duration: i64,
    /// Silence / no picture before the track starts, when it starts after the part does (track units).
    lead: i64,
    /// AAC decoders need the packet before the first one they play.
    roll: Option<i16>,
}

impl TrackPlan {
    fn bytes(&self, file: &Mp4File) -> u64 {
        file.tracks[self.time.index].samples[self.first..=self.last].iter().map(|s| u64::from(s.size)).sum()
    }
}

/// Each piece of the part `[start, end)` of `file` (see [`pieces`]) with what each track copies
/// for it; pieces that show nothing are left out.
fn plan_pieces(file: &Mp4File, start: Tick, end: Option<Tick>) -> Vec<Vec<Option<TrackPlan>>> {
    pieces(file, start, end).iter().map(|p| p.tracks.iter().map(|t| plan_track(file, t, p.start, p.end)).collect::<Vec<_>>()).filter(|ps| ps.iter().any(Option::is_some)).collect()
}

/// The samples and edit of track `tt` for the part `[start, end)`; `None` when the track has
/// nothing to show in it.
fn plan_track(file: &Mp4File, tt: &TrackTime, start: Tick, end: Option<Tick>) -> Option<TrackPlan> {
    let t = &file.tracks[tt.index];
    let s = &t.samples;
    let ts = i64::from(tt.timescale);
    // presentation time → raw pts
    let raw = |x: Tick| x.to_rational_round(1, ts).saturating_sub(tt.offset);
    let start_raw = raw(start);
    // the part ends at its end, or where the track's stretch of the media does
    let end_raw = match end.map(raw) {
        Some(e) => Some(e.min(tt.to)),
        None => (tt.to != i64::MAX).then_some(tt.to),
    };
    let first_pts = s.iter().map(|x| x.pts).min()?;
    let shown_from = start_raw.max(first_pts).max(tt.from);
    if end_raw.is_some_and(|e| shown_from >= e) {
        return None;
    }
    let at_start = t.sample_at_pts(shown_from)?;
    let first = match tt.kind {
        TrackKind::Video => {
            // the keyframe the picture at the start decodes from
            let mut k = t.sync_sample_before(at_start);
            while k > 0 && s[k].pts > shown_from {
                k = t.sync_sample_before(k - 1);
            }
            k
        }
        _ if t.pcm_chunked => at_start,
        _ => at_start.saturating_sub(1),
    };
    let last = match end_raw {
        None => s.len() - 1,
        Some(e) => {
            // decode order: from the first sample decoded at or after the end on, everything is
            // presented at or after it (pts ≥ dts), give or take negative composition offsets
            let j = s.partition_point(|x| x.dts < e);
            (first..(j + 16).min(s.len())).rev().find(|&i| s[i].pts < e)?
        }
    };
    let natural_end = (first..=last).map(|i| s[i].pts.saturating_add(i64::from(s[i].duration))).max()?;
    let stop = end_raw.map_or(natural_end, |e| e.min(natural_end));
    let duration = stop - shown_from;
    if duration <= 0 {
        return None;
    }
    let roll = matches!(t.codec(), Some(CodecConfig::Aac(_))).then_some(-1);
    Some(TrackPlan { time: *tt, first, last, media_time: shown_from - s[first].dts, duration, lead: shown_from - start_raw, roll })
}

fn write_part<W: Read + Write + Seek>(src: &File, file: &Mp4File, plans: &[TrackPlan], out: W, brand: Brand, progress: &Progress) -> Result<(), SplitError> {
    // movie time in the video's units, so the edits are as exact as the frames
    let movie_ts = plans.iter().find(|p| p.time.kind == TrackKind::Video).or(plans.first()).map_or(1000, |p| p.time.timescale);
    let mut opts = WriterOptions::new(brand);
    opts.movie_timescale = movie_ts;
    let mut w = Mp4Writer::new(out, opts).map_err(failed)?;
    let mut ids = Vec::with_capacity(plans.len());
    for p in plans {
        let t = &file.tracks[p.time.index];
        if t.samples[p.first..=p.last].iter().any(|s| s.description_index > 1) {
            return Err(failed(t!("error-format-changes-in-the-part")));
        }
        let ts = i64::from(p.time.timescale);
        let to_movie = |d: i64| u64::try_from(Tick::from_rational(d, 1, ts).to_rational_round(1, i64::from(movie_ts))).unwrap_or(0);
        let mut cfg = TrackConfig::new(t.entries[0].clone(), t.timescale);
        if !t.language.is_empty() {
            cfg.language.clone_from(&t.language);
        }
        if !t.handler_name.is_empty() {
            cfg.handler_name = Some(t.handler_name.clone());
        }
        cfg.roll_distance = p.roll;
        let lead = to_movie(p.lead);
        if lead > 0 {
            cfg.edits.push(Edit { segment_duration: lead, media_time: -1, media_rate: RATE_1 });
        }
        cfg.edits.push(Edit { segment_duration: to_movie(p.duration).max(1), media_time: p.media_time, media_rate: RATE_1 });
        ids.push(w.add_track(cfg).map_err(failed)?);
    }
    // interleave the tracks by when their samples are needed
    let mut order: Vec<(Tick, usize, usize)> = Vec::new();
    for (k, p) in plans.iter().enumerate() {
        let t = &file.tracks[p.time.index];
        let ts = i64::from(p.time.timescale);
        let base = t.samples[p.first].dts;
        for (i, s) in t.samples.iter().enumerate().take(p.last + 1).skip(p.first) {
            let at = Tick::from_rational(s.dts - base - p.media_time + p.lead, 1, ts);
            order.push((at, k, i));
        }
    }
    order.sort_by_key(|&(at, k, i)| (at, k, i));
    let mut buf = Vec::new();
    for (_, k, i) in order {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err(SplitError::Cancelled);
        }
        let s = file.tracks[plans[k].time.index].samples[i];
        buf.resize(s.size as usize, 0);
        src.read_at(s.offset, &mut buf).map_err(failed)?;
        let composition_offset = i32::try_from(s.pts - s.dts).map_err(|_| failed(t!("error-offset")))?;
        w.write_sample(ids[k], WriteSample { data: &buf, duration: s.duration, composition_offset, is_sync: s.is_sync }).map_err(failed)?;
        progress.done.fetch_add(u64::from(s.size), Ordering::Relaxed);
    }
    let mut out = w.finish_faststart().map_err(failed)?;
    out.flush().map_err(failed)?;
    Ok(())
}

/// A file with a write buffer that a seek or read flushes first: the muxer writes one sample at a
/// time, and moves the media data once at the end (fast start), which needs reading it back.
struct BufFile {
    f: File,
    pending: Vec<u8>,
}

const BUF_CAP: usize = 4 << 20;

impl BufFile {
    fn new(f: File) -> Self {
        BufFile { f, pending: Vec::with_capacity(BUF_CAP) }
    }

    fn drain(&mut self) -> io::Result<()> {
        if !self.pending.is_empty() {
            self.f.write_all(&self.pending)?;
            self.pending.clear();
        }
        Ok(())
    }
}

impl Write for BufFile {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.pending.len() + b.len() > BUF_CAP {
            self.drain()?;
        }
        if b.len() >= BUF_CAP {
            return self.f.write(b);
        }
        self.pending.extend_from_slice(b);
        Ok(b.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.drain()?;
        self.f.flush()
    }
}

impl Seek for BufFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.drain()?;
        self.f.seek(pos)
    }
}

impl Read for BufFile {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.drain()?;
        self.f.read(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parts_are_numbered_after_a_dash() {
        assert_eq!(super::part_file_name("2026-11-30_15-27-40", 1, "mp4"), "2026-11-30_15-27-40-01.mp4");
        assert_eq!(super::part_file_name("clip", 12, "mov"), "clip-12.mov");
        assert_eq!(super::part_file_name("clip", 123, "mp4"), "clip-123.mp4");
    }
}
