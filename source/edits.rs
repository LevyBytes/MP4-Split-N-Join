//! Files whose tracks have more than one edit list entry, as joined videos have (one entry per
//! part). FilmCraft's reader places all of a track's samples with the first entry's offset, so in a
//! joined video the later parts' hidden lead-in pictures would show and everything after them would
//! come late. Here each entry places its own stretch of the media, as ffmpeg's reader does: the
//! frame list ([`crate::timeline`]), the picture and the sound ([`wrap`]), and the samples a part
//! copies ([`crate::timeline::pieces`]) all follow the edit list.
//!
//! [`crate::split::join`] writes each part's samples after every picture of the part before, so
//! the stretches never share media, and a time in the media names one sample.

use std::sync::Arc;

use filmcraft_frame::{AudioBuffer, VideoFrame};
use filmcraft_isobmff::{Mp4File, Track, TrackKind};
use filmcraft_media::{FrameRequest, MediaInfo, MediaSource, Result, SharedSource};
use filmcraft_time::Tick;

use crate::timeline::playable;

/// Normal playback speed in an edit (16.16 fixed point).
const RATE_1: i32 = 0x1_0000;

/// What one edit list entry shows: the media from `from` to `to` (track units, end exclusive),
/// from `start` to `end` on the presentation timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub start: Tick,
    pub end: Tick,
    pub from: i64,
    pub to: i64,
}

impl Stretch {
    /// Presentation time is `pts + offset` (track units) in this stretch.
    pub fn offset(&self, timescale: u32) -> i64 {
        self.start.to_rational_round(1, i64::from(timescale)).saturating_sub(self.from)
    }
}

/// The stretches of `t`'s edit list when two or more entries show media, all at normal speed and
/// each after the one before in both the media and the presentation; `None` otherwise, when the
/// first entry's offset places every sample.
pub fn stretches(file: &Mp4File, t: &Track) -> Option<Vec<Stretch>> {
    if file.fragmented || file.timescale == 0 || t.timescale == 0 {
        return None;
    }
    let movie = i64::from(file.timescale);
    let ts = i64::from(t.timescale);
    let mut at: i64 = 0;
    let mut out: Vec<Stretch> = Vec::new();
    for e in &t.edits {
        let d = i64::try_from(e.segment_duration).ok()?;
        let next = at.checked_add(d)?;
        if e.media_time >= 0 {
            if e.media_rate != RATE_1 {
                return None;
            }
            let (start, end) = (Tick::from_rational(at, 1, movie), Tick::from_rational(next, 1, movie));
            let from = e.media_time;
            out.push(Stretch { start, end, from, to: from.checked_add((end - start).to_rational_round(1, ts))? });
        }
        at = next;
    }
    let ordered = out.windows(2).all(|w| w[0].to <= w[1].from && w[0].end <= w[1].start);
    (out.len() > 1 && ordered).then_some(out)
}

/// The stretch that shows media time `pts`, if any.
pub fn stretch_of(stretches: &[Stretch], pts: i64) -> Option<&Stretch> {
    let k = stretches.partition_point(|s| s.from <= pts).checked_sub(1)?;
    stretches.get(k).filter(|s| pts < s.to)
}

/// The media time (track units) shown at presentation time `t`: before the first stretch its
/// first, between stretches and after the last the last one shown.
pub fn media_at(stretches: &[Stretch], timescale: u32, t: Tick) -> i64 {
    let Some(first) = stretches.first() else { return 0 };
    let k = stretches.partition_point(|s| s.start <= t).saturating_sub(1);
    let s = stretches.get(k).unwrap_or(first);
    let into = if t <= s.start { 0 } else { (t - s.start).to_rational_round(1, i64::from(timescale)) };
    s.from.saturating_add(into).clamp(s.from, (s.to - 1).max(s.from))
}

/// How one track of a wrapped source maps presentation time to FilmCraft's.
#[derive(Clone, Debug)]
struct TrackMap {
    stretches: Vec<Stretch>,
    timescale: u32,
    /// FilmCraft's reader shows media time `m` at `m + edit_offset` (track units).
    edit_offset: i64,
}

impl TrackMap {
    fn of(file: &Mp4File, t: &Track) -> Option<TrackMap> {
        stretches(file, t).map(|stretches| TrackMap { stretches, timescale: t.timescale, edit_offset: t.edit_offset })
    }

    /// FilmCraft's time for media time `m`.
    fn inner(&self, m: i64) -> Tick {
        Tick::from_rational(m.saturating_add(self.edit_offset), 1, i64::from(self.timescale))
    }
}

/// FilmCraft's source for `file`, made to follow every edit list entry when a track has several.
struct Edited {
    inner: SharedSource,
    video: Option<TrackMap>,
    /// By audio stream (FilmCraft's order: the playable audio tracks in file order).
    audio: Vec<Option<TrackMap>>,
}

/// `source` (FilmCraft's reader of `file`) as is, or wrapped when one of its tracks has several
/// edit list entries that show media.
pub fn wrap(source: SharedSource, file: &Mp4File) -> SharedSource {
    let video = file.tracks.iter().find(|t| t.kind == TrackKind::Video && playable(t)).and_then(|t| TrackMap::of(file, t));
    let audio: Vec<Option<TrackMap>> = file.tracks.iter().filter(|t| t.kind == TrackKind::Audio && playable(t)).map(|t| TrackMap::of(file, t)).collect();
    if video.is_none() && audio.iter().all(Option::is_none) {
        return source;
    }
    Arc::new(Edited { inner: source, video, audio })
}

impl MediaSource for Edited {
    fn info(&self) -> &MediaInfo {
        self.inner.info()
    }

    fn video_frame(&self, req: FrameRequest) -> Result<Arc<VideoFrame>> {
        let Some(map) = &self.video else { return self.inner.video_frame(req) };
        let m = media_at(&map.stretches, map.timescale, req.time);
        self.inner.video_frame(FrameRequest { time: map.inner(m), ..req })
    }

    fn audio(&self, start: i64, frames: usize, sample_rate: u32) -> Result<AudioBuffer> {
        self.audio_stream(0, start, frames, sample_rate)
    }

    fn audio_stream(&self, stream: usize, start: i64, frames: usize, sample_rate: u32) -> Result<AudioBuffer> {
        let Some(map) = self.audio.get(stream).and_then(Option::as_ref) else { return self.inner.audio_stream(stream, start, frames, sample_rate) };
        let channels = self.info().audio_streams.get(stream).map_or(2, |a| a.channels.max(1) as usize);
        let mut out = AudioBuffer::silence(sample_rate, channels, frames);
        let rate = i64::from(sample_rate);
        let end = start.saturating_add(i64::try_from(frames).unwrap_or(i64::MAX));
        // each stretch the window overlaps, read where FilmCraft's reader has that media
        for s in &map.stretches {
            let (a, b) = (s.start.to_rational_round(1, rate), s.end.to_rational_round(1, rate));
            let (lo, hi) = (start.max(a), end.min(b));
            if lo >= hi {
                continue;
            }
            let from = map.inner(s.from).to_rational_round(1, rate) + (lo - a);
            let n = usize::try_from(hi - lo).unwrap_or(0);
            let got = self.inner.audio_stream(stream, from, n, sample_rate)?;
            let at = usize::try_from(lo - start).unwrap_or(0);
            for (dst, src) in out.channels.iter_mut().zip(&got.channels) {
                let k = n.min(src.len()).min(dst.len().saturating_sub(at));
                dst[at..at + k].copy_from_slice(&src[..k]);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(start: i64, end: i64, from: i64, to: i64) -> Stretch {
        Stretch { start: Tick::from_rational(start, 1, 100), end: Tick::from_rational(end, 1, 100), from, to }
    }

    #[test]
    fn a_time_maps_to_the_media_its_stretch_shows() {
        // two parts: 0 to 1 s shows media 50..150, 1 to 1.5 s shows media 400..450 (track units of 1/100 s)
        let st = [s(0, 100, 50, 150), s(100, 150, 400, 450)];
        let at = |c: i64| media_at(&st, 100, Tick::from_rational(c, 1, 100));
        assert_eq!((at(0), at(99), at(100), at(149)), (50, 149, 400, 449));
        // past the end: the last media shown
        assert_eq!(at(400), 449);
        assert_eq!(stretch_of(&st, 120).map(|x| x.from), Some(50));
        assert_eq!(stretch_of(&st, 150), None, "media between the stretches is hidden");
        assert_eq!(stretch_of(&st, 49), None, "lead-in before the first stretch is hidden");
        assert_eq!(st[1].offset(100), 100 - 400);
    }
}
