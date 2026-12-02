//! The join: parts of the open videos in the order they are written, and whether they can be joined
//! without re-encoding.
//!
//! A part in the join keeps its own start and end, so changing a video's split points later never
//! changes the join behind the user's back.
//!
//! When the parts were recorded at different frame rates the joined video plays at one of them
//! (or another chosen rate): every frame of every part is kept, and a part recorded at another rate
//! plays faster or slower for it (`Join::frame`). Times in the join are then joined times; each
//! part's own start and end stay times in its video.
//!
//! `join/describe.rs`: how a format reads, and why a part does not join the others.

use filmcraft_isobmff::{CodecConfig, Mp4File, SampleEntry, TrackKind};
use filmcraft_time::Tick;

use crate::timeline::{Timeline, track_times};

mod describe;

/// One part of one video, in the join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The video's number (V1, V2, …).
    pub video: usize,
    /// The part's number in that video when it was added (P1, P2, …).
    pub part: usize,
    pub start: Tick,
    pub end: Tick,
    /// One frame of its video: the rate it was recorded at.
    pub frame: Tick,
}

impl Piece {
    /// How long it plays as recorded.
    pub fn length(&self) -> Tick {
        self.end - self.start
    }
}

/// Frame lengths within 1 % are the same rate (frame times are rounded to each file's units).
pub fn same_rate(a: Tick, b: Tick) -> bool {
    (a.0 - b.0).unsigned_abs() as f64 <= b.0.unsigned_abs() as f64 * 0.01
}

/// `t × num / den`, rounded up (so a time taken back and forth never lands in the frame before).
fn scale(t: Tick, num: Tick, den: Tick) -> Tick {
    let (n, d) = (i128::from(t.0) * i128::from(num.0), i128::from(den.0.max(1)));
    Tick(i64::try_from(n.div_euclid(d) + i128::from(n.rem_euclid(d) != 0)).unwrap_or(i64::MAX))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Join {
    pub pieces: Vec<Piece>,
    /// The frame length the joined video plays at when its parts' rates differ; `None`: each part
    /// plays as recorded.
    pub frame: Option<Tick>,
}

impl Join {
    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// The frame length piece `p` plays at, when it is not the one it was recorded at.
    fn retime(&self, p: &Piece) -> Option<Tick> {
        self.frame.filter(|&f| !same_rate(p.frame, f))
    }

    /// Whether piece `i` plays at another rate than it was recorded at.
    pub fn retimed(&self, i: usize) -> bool {
        self.pieces.get(i).is_some_and(|p| self.retime(p).is_some())
    }

    /// How many times faster than recorded piece `i` plays (below 1: slower).
    pub fn speed(&self, i: usize) -> f64 {
        self.pieces.get(i).and_then(|p| self.retime(p).map(|f| p.frame.0 as f64 / f.0.max(1) as f64)).unwrap_or(1.0)
    }

    /// `src` of piece `p`'s own time, in the joined video.
    fn joined_of(&self, p: &Piece, src: Tick) -> Tick {
        self.retime(p).map_or(src, |f| scale(src, f, p.frame))
    }

    /// `src` into piece `i` (its video's time), as time in the joined video.
    pub fn joined(&self, i: usize, src: Tick) -> Tick {
        self.pieces.get(i).map_or(src, |p| self.joined_of(p, src))
    }

    /// `off` into piece `i` in the joined video, as its video's time.
    pub fn source(&self, i: usize, off: Tick) -> Tick {
        self.pieces.get(i).map_or(off, |p| self.retime(p).map_or(off, |f| scale(off, p.frame, f)))
    }

    /// How long piece `i` plays in the joined video.
    pub fn shown(&self, i: usize) -> Tick {
        self.pieces.get(i).map_or(Tick::ZERO, |p| self.joined_of(p, p.length()))
    }

    /// How long the joined video plays.
    pub fn total(&self) -> Tick {
        self.pieces.iter().fold(Tick::ZERO, |sum, p| sum + self.joined_of(p, p.length()))
    }

    /// Where piece `i` starts in the joined video.
    pub fn start_of(&self, i: usize) -> Tick {
        self.pieces.iter().take(i).fold(Tick::ZERO, |sum, p| sum + self.joined_of(p, p.length()))
    }

    /// The piece shown at joined time `t` and how far into it (joined time); past the end, the end
    /// of the last.
    pub fn at(&self, t: Tick) -> Option<(usize, Tick)> {
        let mut start = Tick::ZERO;
        for (i, p) in self.pieces.iter().enumerate() {
            let end = start + self.joined_of(p, p.length());
            if t < end {
                return Some((i, (t - start).max(Tick::ZERO)));
            }
            start = end;
        }
        let last = self.pieces.len().checked_sub(1)?;
        Some((last, self.shown(last)))
    }

    /// The frame length the joined video plays at for `choice` (`custom_fps` frames a second for
    /// [`crate::settings::RateChoice::Custom`]); `None` when every part was recorded at the same rate.
    pub fn frame_for(&self, choice: crate::settings::RateChoice, custom_fps: f64) -> Option<Tick> {
        use crate::settings::RateChoice;
        let first = self.pieces.first()?.frame;
        if self.pieces.iter().all(|p| same_rate(p.frame, first)) {
            return None;
        }
        let frames = self.pieces.iter().map(|p| p.frame);
        Some(match choice {
            RateChoice::Lowest => frames.max()?,
            RateChoice::Highest => frames.min()?,
            RateChoice::Custom => frame_of_fps(custom_fps),
        })
    }

    pub fn add(&mut self, piece: Piece) {
        self.pieces.push(piece);
    }

    pub fn remove(&mut self, i: usize) -> Option<Piece> {
        (i < self.pieces.len()).then(|| self.pieces.remove(i))
    }

    /// Move piece `from` into gap `gap` (0 before the first piece, `len` after the last), as a drop
    /// between two parts does. Returns where it now is.
    pub fn move_to(&mut self, from: usize, gap: usize) -> usize {
        if from >= self.pieces.len() {
            return from;
        }
        let p = self.pieces.remove(from);
        let to = if gap > from { gap - 1 } else { gap }.min(self.pieces.len());
        self.pieces.insert(to, p);
        to
    }

    /// Take out every piece of video `video`; returns how many there were.
    pub fn remove_video(&mut self, video: usize) -> usize {
        let before = self.pieces.len();
        self.pieces.retain(|p| p.video != video);
        before - self.pieces.len()
    }

    pub fn count_of(&self, video: usize) -> usize {
        self.pieces.iter().filter(|p| p.video == video).count()
    }

    pub fn contains(&self, video: usize, start: Tick, end: Tick) -> bool {
        self.pieces.iter().any(|p| p.video == video && p.start == start && p.end == end)
    }

    /// How many different videos the pieces come from.
    pub fn videos(&self) -> usize {
        let mut v: Vec<usize> = self.pieces.iter().map(|p| p.video).collect();
        v.sort_unstable();
        v.dedup();
        v.len()
    }
}

/// One copied track's format.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackFormat {
    pub kind: TrackKind,
    pub timescale: u32,
    pub entry: SampleEntry,
}

/// What a video's parts must share with the others' to be joined without re-encoding.
#[derive(Clone, Debug, PartialEq)]
pub struct Format {
    pub tracks: Vec<TrackFormat>,
    pub width: u32,
    pub height: u32,
    /// Frames per second, from the frame count and the length.
    pub fps: f64,
}

/// Whether two sample descriptions describe the same stream: the same codec and its settings
/// record byte for byte, picture size and shape, or sound format. Names and bit rates may differ.
pub fn same_entry(a: &SampleEntry, b: &SampleEntry) -> bool {
    a.format == b.format && same_codec(&a.codec, &b.codec) && same_shape(a, b)
}

/// [`same_entry`], but two H.264 streams may differ in their rate (level and timing): parts of
/// them join once the joined video plays every frame at one rate.
pub fn same_entry_but_rate(a: &SampleEntry, b: &SampleEntry) -> bool {
    let codec = match (&a.codec, &b.codec) {
        (CodecConfig::Avc(x), CodecConfig::Avc(y)) => crate::h264::joinable(x, y),
        (x, y) => same_codec(x, y),
    };
    a.format == b.format && codec && same_shape(a, b)
}

/// The same picture size and shape, or sound format.
fn same_shape(a: &SampleEntry, b: &SampleEntry) -> bool {
    match (&a.video, &b.video) {
        (Some(x), Some(y)) if (x.width, x.height, x.pixel_aspect, &x.color) != (y.width, y.height, y.pixel_aspect, &y.color) => return false,
        (Some(_), None) | (None, Some(_)) => return false,
        _ => {}
    }
    match (&a.audio, &b.audio) {
        (Some(x), Some(y)) => x.channels == y.channels && x.sample_rate == y.sample_rate && x.sample_size == y.sample_size,
        (None, None) => true,
        _ => false,
    }
}

/// The codec settings decoding depends on. AAC's decoder descriptor also carries the bit rates
/// and buffer size of one file's stream, which differ between any two recordings: they are left
/// out, and its AudioSpecificConfig must match.
fn same_codec(a: &CodecConfig, b: &CodecConfig) -> bool {
    match (a, b) {
        (CodecConfig::Aac(x), CodecConfig::Aac(y)) => (&x.asc, x.object_type, x.sample_rate, x.channel_config) == (&y.asc, y.object_type, y.sample_rate, y.channel_config),
        _ => a == b,
    }
}

/// One frame at `fps` frames a second; 23.976, 29.97, 59.94 and 119.88 are the NTSC rates
/// (24, 30, 60 and 120 × 1000 / 1001).
pub fn frame_of_fps(fps: f64) -> Tick {
    let fps = if fps.is_finite() { fps.clamp(1.0, 1000.0) } else { 30.0 };
    for whole in [24.0, 30.0, 60.0, 120.0] {
        if (fps - whole * 1000.0 / 1001.0).abs() < 0.005 {
            return Tick::from_rational(1001, 1, (whole * 1000.0) as i64);
        }
    }
    Tick::from_rational(1000, 1, (fps * 1000.0).round() as i64)
}

/// The rate of `frame` as a fraction `(num, den)` frames a second, in lowest terms.
pub fn rate_of(frame: Tick) -> (u32, u32) {
    let (mut a, mut b) = (filmcraft_time::TICKS_PER_SECOND, frame.0.max(1));
    let (n, d) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    (u32::try_from(n / a).unwrap_or(u32::MAX), u32::try_from(d / a).unwrap_or(u32::MAX))
}

/// `60`, or `29.97` when it is not whole.
pub fn fps_text(fps: f64) -> String {
    if (fps - fps.round()).abs() < 0.01 { format!("{fps:.0}") } else { format!("{fps:.2}") }
}

impl Format {
    /// The format of `file`, whose video timeline is `timeline` and picture `width` × `height`.
    pub fn of(file: &Mp4File, timeline: &Timeline, width: u32, height: u32) -> Format {
        let tracks = track_times(file).iter().filter_map(|t| file.tracks[t.index].entries.first().map(|e| TrackFormat { kind: t.kind, timescale: t.timescale, entry: e.clone() })).collect();
        let fps = timeline.frames.len() as f64 / timeline.duration.seconds().max(1e-9);
        Format { tracks, width, height, fps }
    }

    fn video(&self) -> Option<&TrackFormat> {
        self.tracks.iter().find(|t| t.kind == TrackKind::Video)
    }

    /// Whether parts of this format join parts of `other` without re-encoding, as recorded.
    pub fn joins(&self, other: &Format) -> bool {
        self.tracks.len() == other.tracks.len() && self.tracks.iter().zip(&other.tracks).all(|(a, b)| a.kind == b.kind && a.timescale == b.timescale && same_entry(&a.entry, &b.entry)) && (self.fps - other.fps).abs() <= other.fps.max(1.0) * 0.01
    }

    /// Whether parts of this format join parts of `other` at another frame rate: H.264 video that
    /// differs only in its rate, and the same sound.
    pub fn joins_retimed(&self, other: &Format) -> bool {
        self.tracks.len() == other.tracks.len()
            && self.tracks.iter().zip(&other.tracks).all(|(a, b)| {
                a.kind == b.kind
                    && match a.kind {
                        TrackKind::Video => matches!(a.entry.codec, CodecConfig::Avc(_)) && same_entry_but_rate(&a.entry, &b.entry),
                        _ => a.timescale == b.timescale && same_entry(&a.entry, &b.entry),
                    }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(x: f64) -> Tick {
        Tick::from_seconds_f64(x)
    }

    fn piece(video: usize, part: usize, a: f64, b: f64) -> Piece {
        Piece { video, part, start: s(a), end: s(b), frame: Tick::from_rational(1, 1, 60) }
    }

    fn join() -> Join {
        Join { pieces: vec![piece(1, 2, 10.0, 20.0), piece(2, 2, 5.0, 8.0), piece(1, 4, 40.0, 50.0)], frame: None }
    }

    #[test]
    fn a_part_at_another_rate_plays_faster_or_slower_and_keeps_every_frame() {
        use crate::settings::RateChoice;
        let mut j = join();
        assert_eq!(j.frame_for(RateChoice::Highest, 30.0), None, "all at 60 fps: nothing to choose");
        // V2-P2 recorded at 30 fps: 3 s of it is 90 frames
        j.pieces[1].frame = Tick::from_rational(1, 1, 30);
        j.frame = j.frame_for(RateChoice::Highest, 30.0);
        assert_eq!(j.frame, Some(Tick::from_rational(1, 1, 60)));
        assert_eq!((j.retimed(0), j.retimed(1)), (false, true));
        assert_eq!(j.speed(1), 2.0);
        assert_eq!(j.shown(1), s(1.5), "90 frames at 60 fps");
        assert_eq!(j.total(), s(21.5));
        assert_eq!(j.start_of(2), s(11.5));
        assert_eq!(j.at(s(10.75)), Some((1, s(0.75))));
        assert_eq!(j.source(1, s(0.75)), s(1.5), "half way into the part is half way into its 3 s");
        assert_eq!(j.joined(1, s(1.5)), s(0.75));
        j.frame = j.frame_for(RateChoice::Lowest, 30.0);
        assert_eq!((j.speed(0), j.speed(1)), (0.5, 1.0), "at 30 fps the 60 fps parts play at half speed");
        assert_eq!(j.total(), s(43.0));
        j.frame = j.frame_for(RateChoice::Custom, 24.0);
        assert_eq!(j.shown(1), s(3.75), "90 frames at 24 fps");
        // taken back and forth, a frame's start never lands in the frame before
        let f = Tick::from_rational(1, 1, 30);
        for k in 0..200 {
            let t = Tick(f.0 * k);
            assert!(j.source(1, j.joined(1, t)) >= t);
        }
    }

    #[test]
    fn rates_are_written_as_fractions() {
        assert_eq!(rate_of(frame_of_fps(60.0)), (60, 1));
        assert_eq!(rate_of(frame_of_fps(29.97)), (30_000, 1_001));
        assert_eq!(rate_of(frame_of_fps(23.976)), (24_000, 1_001));
        assert_eq!(rate_of(frame_of_fps(25.0)), (25, 1));
        assert_eq!(rate_of(frame_of_fps(12.5)), (25, 2));
    }

    #[test]
    fn joined_time_runs_through_the_pieces_in_order() {
        let j = join();
        assert_eq!(j.total(), s(23.0));
        assert_eq!(j.start_of(2), s(13.0));
        assert_eq!(j.at(s(0.0)), Some((0, s(0.0))));
        assert_eq!(j.at(s(10.0)), Some((1, s(0.0))), "a seam belongs to the piece after it");
        assert_eq!(j.at(s(14.5)), Some((2, s(1.5))));
        assert_eq!(j.at(s(99.0)), Some((2, s(10.0))), "past the end: the end of the last piece");
        assert_eq!(Join::default().at(s(1.0)), None);
    }

    #[test]
    fn a_dropped_piece_lands_in_the_gap_it_was_dropped_in() {
        let order = |j: &Join| j.pieces.iter().map(|p| (p.video, p.part)).collect::<Vec<_>>();
        let mut j = join();
        assert_eq!(j.move_to(2, 1), 1, "the last piece dropped between the first two");
        assert_eq!(order(&j), [(1, 2), (1, 4), (2, 2)]);
        let mut j = join();
        assert_eq!(j.move_to(0, 3), 2, "the first piece dropped after the last");
        assert_eq!(order(&j), [(2, 2), (1, 4), (1, 2)]);
        let mut j = join();
        assert_eq!(j.move_to(1, 1), 1, "dropped where it was");
        assert_eq!(j.move_to(1, 2), 1, "the gap right after itself is where it was too");
        assert_eq!(order(&j), order(&join()));
        assert_eq!(j.move_to(0, 99), 2, "a gap past the end is the end");
    }

    #[test]
    fn closing_a_video_takes_its_pieces_out() {
        let mut j = join();
        assert_eq!(j.videos(), 2);
        assert_eq!(j.count_of(1), 2);
        assert!(j.contains(2, s(5.0), s(8.0)));
        assert_eq!(j.remove_video(1), 2);
        assert_eq!(j.len(), 1);
        assert_eq!(j.remove(5), None);
        assert_eq!(j.remove(0), Some(piece(2, 2, 5.0, 8.0)));
        assert!(j.is_empty());
    }

    #[test]
    fn aac_bit_rates_do_not_stop_a_join() {
        use filmcraft_isobmff::AacConfig;
        let aac = |asc: &[u8], avg: u32| CodecConfig::Aac(AacConfig { asc: asc.to_vec(), object_type: 2, sample_rate: 48_000, channel_config: 2, max_bitrate: avg + 1000, avg_bitrate: avg, buffer_size: 0 });
        // two recordings with the same settings: ffmpeg's test files measured 127 545 and 127 724 bit/s
        assert!(same_codec(&aac(&[0x11, 0x90], 127_545), &aac(&[0x11, 0x90], 127_724)));
        assert!(!same_codec(&aac(&[0x11, 0x90], 127_545), &aac(&[0x11, 0x88], 127_545)), "another AudioSpecificConfig (44.1 kHz) does not match");
        assert!(!same_codec(&aac(&[0x11, 0x90], 127_545), &CodecConfig::Mp3));
    }

    #[test]
    fn frame_rates_read_as_people_say_them() {
        assert_eq!(fps_text(60.0), "60");
        assert_eq!(fps_text(59.999), "60");
        assert_eq!(fps_text(29.97), "29.97");
    }
}
