//! The two places an H.264 sequence parameter set says how fast its stream plays: the level (how
//! many macroblocks a second the decoder must manage) and the VUI timing (`num_units_in_tick`,
//! `time_scale`). Recordings that differ only there join without re-encoding once one header says
//! the joined rate ([`joinable`], [`retimed`]); players take each frame's time from the MP4 file.
//!
//! Field order: ITU-T H.264 (08/2024) 7.3.2.1.1 and E.1.1. Levels: Table A-1.

use filmcraft_isobmff::{AvcConfig, CodecConfig, SampleEntry};

/// The NAL unit's payload without emulation prevention bytes (`00 00 03` → `00 00`).
fn unescape(nal: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nal.len());
    let mut zeros = 0;
    for &b in nal {
        if zeros >= 2 && b == 3 {
            zeros = 0;
            continue;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        out.push(b);
    }
    out
}

/// The payload with emulation prevention bytes put back where a start code could be read.
fn escape(rbsp: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rbsp.len() + 4);
    let mut zeros = 0;
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            zeros = 0;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        out.push(b);
    }
    out
}

struct Bits<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn bit(&mut self) -> Option<u32> {
        let byte = *self.b.get(self.pos / 8)?;
        let v = (byte >> (7 - self.pos % 8)) & 1;
        self.pos += 1;
        Some(u32::from(v))
    }

    fn u(&mut self, n: u32) -> Option<u32> {
        (0..n).try_fold(0u32, |v, _| Some((v << 1) | self.bit()?))
    }

    fn flag(&mut self) -> Option<bool> {
        self.bit().map(|b| b == 1)
    }

    /// Exp-Golomb, unsigned.
    fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while self.bit()? == 0 {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        Some((1u32 << zeros) - 1 + self.u(zeros)?)
    }

    fn se(&mut self) -> Option<i32> {
        let k = self.ue()?;
        Some(if k % 2 == 1 { (k / 2 + 1) as i32 } else { -((k / 2) as i32) })
    }

    fn scaling_list(&mut self, size: usize) -> Option<()> {
        let (mut last, mut next) = (8i32, 8i32);
        for _ in 0..size {
            if next != 0 {
                next = (last + self.se()? + 256) % 256;
            }
            if next != 0 {
                last = next;
            }
        }
        Some(())
    }
}

/// The bit where `num_units_in_tick` starts in `rbsp` (an SPS NAL unit, header byte included);
/// `Some(None)` when it has no timing; `None` when it cannot be read.
fn timing_at(rbsp: &[u8]) -> Option<Option<usize>> {
    let mut r = Bits { b: rbsp, pos: 8 };
    let profile = r.u(8)?;
    r.u(16)?; // constraint flags, level
    r.ue()?; // seq_parameter_set_id
    if matches!(profile, 100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128 | 138 | 139 | 134 | 135) {
        let chroma = r.ue()?;
        if chroma == 3 {
            r.flag()?;
        }
        r.ue()?;
        r.ue()?;
        r.flag()?;
        if r.flag()? {
            for i in 0..if chroma == 3 { 12 } else { 8 } {
                if r.flag()? {
                    r.scaling_list(if i < 6 { 16 } else { 64 })?;
                }
            }
        }
    }
    r.ue()?; // log2_max_frame_num_minus4
    match r.ue()? {
        0 => {
            r.ue()?;
        }
        1 => {
            r.flag()?;
            r.se()?;
            r.se()?;
            for _ in 0..r.ue()? {
                r.se()?;
            }
        }
        _ => {}
    }
    r.ue()?; // max_num_ref_frames
    r.flag()?;
    r.ue()?;
    r.ue()?;
    if !r.flag()? {
        r.flag()?; // mb_adaptive_frame_field_flag
    }
    r.flag()?;
    if r.flag()? {
        for _ in 0..4 {
            r.ue()?;
        }
    }
    if !r.flag()? {
        return Some(None); // no VUI
    }
    if r.flag()? && r.u(8)? == 255 {
        r.u(32)?; // sar_width, sar_height
    }
    if r.flag()? {
        r.flag()?;
    }
    if r.flag()? {
        r.u(4)?;
        if r.flag()? {
            r.u(24)?;
        }
    }
    if r.flag()? {
        r.ue()?;
        r.ue()?;
    }
    Some(r.flag()?.then_some(r.pos))
}

/// An SPS with its level and timing left out, to compare two of them.
fn without_rate(sps: &[u8]) -> Option<Vec<u8>> {
    let mut r = unescape(sps);
    let at = timing_at(&r)?;
    *r.get_mut(3)? = 0;
    if let Some(at) = at {
        for i in at..at + 64 {
            r[i / 8] &= !(0x80 >> (i % 8));
        }
    }
    Some(r)
}

/// Whether two H.264 settings records describe the same stream but for its rate.
pub fn joinable(a: &AvcConfig, b: &AvcConfig) -> bool {
    (a.profile, a.compatibility, a.length_size, &a.pps, &a.ext) == (b.profile, b.compatibility, b.length_size, &b.pps, &b.ext) && a.sps.len() == b.sps.len() && a.sps.iter().zip(&b.sps).all(|(x, y)| without_rate(x).is_some_and(|x| Some(x) == without_rate(y)))
}

/// `sps` with `level` and the timing of `num / den` frames a second (`num_units_in_tick = den`,
/// `time_scale = 2 × num`, as x264 writes them); `None` when it cannot be read.
fn retime_sps(sps: &[u8], level: u8, num: u32, den: u32) -> Option<Vec<u8>> {
    let mut r = unescape(sps);
    let at = timing_at(&r)?;
    *r.get_mut(3)? = level;
    if let Some(at) = at {
        let value = (u64::from(den) << 32) | u64::from(num.checked_mul(2)?);
        for k in 0..64 {
            let (i, on) = (at + k, (value >> (63 - k)) & 1 == 1);
            if on {
                r[i / 8] |= 0x80 >> (i % 8);
            } else {
                r[i / 8] &= !(0x80 >> (i % 8));
            }
        }
    }
    Some(escape(&r))
}

/// The lowest level that decodes `width` × `height` at `fps` (Table A-1's frame size and
/// macroblock rate), 52 when nothing up to 6.2 does.
pub fn level_for(width: u32, height: u32, fps: f64) -> u8 {
    const LEVELS: [(u8, u64, u64); 19] = [(10, 1_485, 99), (11, 3_000, 396), (12, 6_000, 396), (13, 11_880, 396), (20, 11_880, 396), (21, 19_800, 792), (22, 20_250, 1_620), (30, 40_500, 1_620), (31, 108_000, 3_600), (32, 216_000, 5_120), (40, 245_760, 8_192), (41, 245_760, 8_192), (42, 522_240, 8_704), (50, 589_824, 22_080), (51, 983_040, 36_864), (52, 2_073_600, 36_864), (60, 4_177_920, 139_264), (61, 8_355_840, 139_264), (62, 16_711_680, 139_264)];
    let frame = u64::from(width.div_ceil(16)) * u64::from(height.div_ceil(16));
    let rate = (frame as f64 * fps).ceil() as u64;
    LEVELS.iter().find(|&&(_, mbps, fs)| frame <= fs && rate <= mbps).map_or(52, |l| l.0)
}

/// `entry` (H.264) saying `num / den` frames a second at `level`; `None` for other codecs or a
/// header that cannot be read.
pub fn retimed(entry: &SampleEntry, level: u8, num: u32, den: u32) -> Option<SampleEntry> {
    let CodecConfig::Avc(c) = &entry.codec else { return None };
    let sps = c.sps.iter().map(|s| retime_sps(s, level, num, den)).collect::<Option<Vec<_>>>()?;
    let mut e = entry.clone();
    e.codec = CodecConfig::Avc(AvcConfig { level, sps, ..c.clone() });
    Some(e)
}

/// The level an H.264 entry says.
pub fn level(entry: &SampleEntry) -> Option<u8> {
    match &entry.codec {
        CodecConfig::Avc(c) => Some(c.level),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    // x264 (ffmpeg 8.1.1, 1280 × 720 testsrc2, High profile): 60 fps and 30 fps
    const SPS60: &str = "67640020acd9405005bb0110000003001000000780f1831960";
    const SPS30: &str = "6764001facd9405005bb0110000003001000000303c0f1831960";

    #[test]
    fn recordings_at_two_rates_differ_only_in_level_and_timing() {
        let (a, b) = (hex(SPS60), hex(SPS30));
        assert!(timing_at(&unescape(&a)).unwrap().is_some());
        assert_eq!(without_rate(&a), without_rate(&b));
        // both carry one emulation prevention byte; the 30 fps header's time scale (60, so 00 00
        // 00 3c) needs a second one, the 60 fps header's (120, 00 00 00 78) does not
        assert_eq!((unescape(&a).len() + 1, unescape(&b).len() + 2), (a.len(), b.len()));
        let other = hex("67640020acd9405005bb0110000003001000000780f1831961");
        assert_ne!(without_rate(&a), without_rate(&other), "another field differs");
    }

    #[test]
    fn retiming_the_30_fps_header_to_60_gives_the_60_fps_header() {
        assert_eq!(retime_sps(&hex(SPS30), 32, 60, 1), Some(hex(SPS60)));
        assert_eq!(retime_sps(&hex(SPS60), 31, 30, 1), Some(hex(SPS30)));
        assert_eq!(escape(&unescape(&hex(SPS30))), hex(SPS30));
    }

    #[test]
    fn levels_follow_the_picture_size_and_rate() {
        assert_eq!(level_for(1280, 720, 60.0), 32, "as x264 chose");
        assert_eq!(level_for(1280, 720, 30.0), 31, "as x264 chose");
        assert_eq!(level_for(1920, 1080, 60.0), 42);
        assert_eq!(level_for(3840, 2160, 60.0), 52);
        assert_eq!(level_for(3840, 2160, 120.0), 60);
    }
}
