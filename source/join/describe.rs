//! How a recording's format reads, and why a part does not join the others, in the window's
//! language: `H.264, 1920 × 1080, 60 fps, AAC 48 kHz stereo`.

use super::*;
use crate::{language, t};

/// The codec's name (`H.264`, `AAC`), or words for one not named here.
fn codec_name(c: &CodecConfig) -> String {
    let name = match c {
        CodecConfig::Avc(_) => "H.264",
        CodecConfig::Hevc(_) => "HEVC",
        CodecConfig::Av1(_) => "AV1",
        CodecConfig::Vp9(_) => "VP9",
        CodecConfig::ProRes { .. } => "ProRes",
        CodecConfig::Aac(_) => "AAC",
        CodecConfig::Mp3 => "MP3",
        CodecConfig::Pcm(_) => "PCM",
        CodecConfig::Opus(_) => "Opus",
        CodecConfig::Flac(_) => "FLAC",
        CodecConfig::Alac { .. } => "ALAC",
        CodecConfig::Ac3 { .. } => "AC-3",
        CodecConfig::Eac3 { .. } => "E-AC-3",
        _ => return t!("codec-other"),
    };
    name.to_owned()
}

/// `AAC 48 kHz stereo`.
fn sound(track: &TrackFormat) -> String {
    let codec = codec_name(&track.entry.codec);
    let Some(a) = &track.entry.audio else { return codec };
    let khz = a.sample_rate / 1000.0;
    let rate = if (khz - khz.round()).abs() < 0.001 { format!("{khz:.0}") } else { format!("{khz:.1}") };
    let channels = match a.channels {
        1 => t!("sound-mono"),
        2 => t!("sound-stereo"),
        n => t!("sound-channels", count = n),
    };
    t!("sound", codec = codec, rate = rate, channels = channels)
}

/// `60 fps`.
fn rate_text(fps: f64) -> String {
    t!("format-fps", rate = fps_text(fps))
}

impl Format {
    fn sounds(&self) -> Vec<String> {
        self.tracks.iter().filter(|t| t.kind == TrackKind::Audio).map(sound).collect()
    }

    /// `H.264, 3840 × 2160, AAC 48 kHz stereo`: [`Format::describe`] without the rate.
    pub fn describe_but_rate(&self) -> String {
        let mut parts = Vec::new();
        if let Some(v) = self.video() {
            parts.push(codec_name(&v.entry.codec));
        }
        parts.push(format!("{} × {}", self.width, self.height));
        parts.extend(self.sounds());
        parts.join(&t!("format-comma"))
    }

    /// `H.264, 3840 × 2160, 60 fps, AAC 48 kHz stereo`.
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if let Some(v) = self.video() {
            parts.push(codec_name(&v.entry.codec));
        }
        parts.push(format!("{} × {}", self.width, self.height));
        parts.push(rate_text(self.fps));
        parts.extend(self.sounds());
        parts.join(&t!("format-comma"))
    }

    /// Why a part of this format, named `name` (`V2-P1`), does not join parts of `others`, as a
    /// sentence that names it; `None` when it does.
    pub fn mismatch(&self, others: &Format, name: &str) -> Option<String> {
        if self.joins(others) || self.joins_retimed(others) {
            return None;
        }
        let mut it = Vec::new();
        let mut them = Vec::new();
        let (vc, oc) = (self.video().map(|t| codec_name(&t.entry.codec)), others.video().map(|t| codec_name(&t.entry.codec)));
        if vc != oc {
            it.push(vc.clone().unwrap_or_else(|| t!("without-video")));
            them.push(oc.clone().unwrap_or_else(|| t!("without-video")));
        }
        if (self.width, self.height) != (others.width, others.height) {
            it.push(format!("{} × {}", self.width, self.height));
            them.push(format!("{} × {}", others.width, others.height));
        }
        let rate_differs = (self.fps - others.fps).abs() > others.fps.max(1.0) * 0.01;
        if rate_differs {
            it.push(rate_text(self.fps));
            them.push(rate_text(others.fps));
        }
        let (a, b) = (self.sounds(), others.sounds());
        if a != b {
            it.push(if a.is_empty() { t!("without-sound") } else { language::list(&a) });
            them.push(if b.is_empty() { t!("without-sound") } else { language::list(&b) });
        }
        if it.is_empty() {
            return Some(match oc {
                Some(codec) => t!("mismatch-settings", name = name, codec = codec),
                None => t!("mismatch-settings-video", name = name),
            });
        }
        let comma = t!("format-comma");
        let sentence = t!("mismatch-facts", name = name, it = it.join(&comma), them = them.join(&comma));
        if it.len() == 1 && rate_differs && vc.as_deref() != Some("H.264") {
            return Some(t!("next-sentence", text = sentence, next = t!("mismatch-rate")));
        }
        Some(sentence)
    }
}
