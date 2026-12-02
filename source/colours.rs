//! The colours of the V(n) and P(n) labels, and of the parts' tags in Split mode (the same P(n)
//! colour wherever a part shows; grey when it is skipped): 24 colours from cyan through yellow and
//! magenta toward black in even steps, then from the first again. P(n) steps 5 colours per number
//! and V(n) 7, so parts next to each other and videos side by side differ at a glance (neighbouring
//! colours of the 24 are too alike to tell apart). The text on each is black or white, whichever
//! reads better, and each label has a 1 px ring in the ink colour.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::look;

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// The 24 colours in order.
pub const SEQUENCE: [Color32; 24] = [hex(0x00a9e0), hex(0x0db6d1), hex(0x06c2c4), hex(0x02ceb4), hex(0x31d89a), hex(0x74dd7c), hex(0xa7dd5a), hex(0xd5db33), hex(0xffd500), hex(0xffc23c), hex(0xfeaf42), hex(0xff9a41), hex(0xff8443), hex(0xff6a48), hex(0xfe4a54), hex(0xf62768), hex(0xe5007e), hex(0xc91870), hex(0xaf2163), hex(0x942556), hex(0x7b2649), hex(0x62263d), hex(0x4a2331), hex(0x322026)];

/// Colours per video number (the owner's choice of 2026-12-01).
pub const VIDEO_STEP: usize = 7;

/// The colour of V(`n`), from 1.
pub fn video(n: usize) -> Color32 {
    SEQUENCE[(n.max(1) - 1) * VIDEO_STEP % SEQUENCE.len()]
}

/// Colours per part number (the owner's choice of 2026-12-02): parts next to each other are at
/// least 0.19 apart in OKLab, where one step apart they were 0.045.
pub const PART_STEP: usize = 5;

/// The colour of P(`n`), from 1.
pub fn part(n: usize) -> Color32 {
    SEQUENCE[(n.max(1) - 1) * PART_STEP % SEQUENCE.len()]
}

fn luminance(c: Color32) -> f64 {
    let lin = |v: u8| {
        let x = f64::from(v) / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG 2 contrast of two colours.
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Black or white, whichever reads better on `c`.
pub fn ink(c: Color32) -> Color32 {
    if contrast(Color32::BLACK, c) >= contrast(Color32::WHITE, c) { Color32::BLACK } else { Color32::WHITE }
}

/// What a tag is drawn in: its fill, its text and its 1 px ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub fill: Color32,
    pub text: Color32,
    pub ring: Color32,
}

/// `c` with black or white text, whichever reads better, and a ring in `ring`.
pub fn coloured(c: Color32, ring: Color32) -> Look {
    Look { fill: c, text: ink(c), ring }
}

/// A part left out (Skip): the palette's greys instead of its colour, as disabled controls are.
pub fn grey(p: &look::Palette) -> Look {
    Look { fill: p.raised, text: p.muted, ring: p.control_line }
}

/// Part `n`'s tag: in its colour when kept, grey when skipped.
pub fn part_look(n: usize, kept: bool, p: &look::Palette) -> Look {
    if kept { coloured(part(n), p.ink) } else { grey(p) }
}

/// Halves side by side, each its own look, with their left edge centred on `at`; the first
/// half's ring goes round them all. `small` draws them 16 px tall in 11 px type instead of 20 px
/// in 12 px. Returns where they went.
fn halves(painter: &Painter, at: Pos2, list: &[(String, Look)], small: bool) -> Rect {
    let (height, font) = if small { (16.0, look::bold(11.0)) } else { (20.0, look::bold(12.0)) };
    let galleys: Vec<_> = list.iter().map(|(t, l)| (painter.layout_no_wrap(t.clone(), font.clone(), l.text), *l)).collect();
    let width: f32 = galleys.iter().map(|(g, _)| g.size().x + 8.0).sum();
    let rect = Rect::from_min_size(pos2(at.x, at.y - height / 2.0), vec2(width, height));
    if let Some((_, first)) = list.first() {
        painter.rect_stroke(rect.expand(0.5), 4.5, Stroke::new(1.0, first.ring), StrokeKind::Middle);
    }
    let mut x = rect.left();
    let count = galleys.len();
    for (i, (g, l)) in galleys.into_iter().enumerate() {
        let w = g.size().x + 8.0;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, height));
        let corners = match (i == 0, i + 1 == count) {
            (true, true) => egui::CornerRadius::same(4),
            (true, false) => egui::CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 },
            (false, true) => egui::CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 },
            (false, false) => egui::CornerRadius::ZERO,
        };
        painter.rect_filled(r, corners, l.fill);
        painter.galley(pos2(r.left() + 4.0, r.center().y - g.size().y / 2.0), g, l.text);
        x += w;
    }
    rect
}

/// The label `V{video}` or `V{video}` `P{part}` with its left edge centred on `at`; `small` draws it
/// 16 px tall in 11 px type instead of 20 px in 12 px. Returns where it went.
pub fn label(painter: &Painter, at: Pos2, video_n: usize, part_n: Option<usize>, small: bool, ring: Color32) -> Rect {
    let mut list = vec![(format!("V{video_n}"), coloured(video(video_n), ring))];
    if let Some(p) = part_n {
        list.push((format!("P{p}"), coloured(part(p), ring)));
    }
    halves(painter, at, &list, small)
}

/// How far a part already in the join fades toward its button's fill in Add parts: its colours
/// duller, so the parts still to add stand out (with a check mark beside it, not by colour alone).
pub const FADE: f32 = 0.6;

/// [`label`] for a part already in the join: each colour faded toward `toward` by [`FADE`], with
/// black or white text again, and the ring in `ring`.
pub fn label_faded(painter: &Painter, at: Pos2, video_n: usize, part_n: usize, small: bool, toward: Color32, ring: Color32) -> Rect {
    let fade = |c: Color32| coloured(c.lerp_to_gamma(toward, FADE), ring);
    halves(painter, at, &[(format!("V{video_n}"), fade(video(video_n))), (format!("P{part_n}"), fade(part(part_n)))], small)
}

/// [`label`] all in one look, such as [`grey`] for a part that is skipped.
pub fn label_in(painter: &Painter, at: Pos2, video_n: usize, part_n: Option<usize>, small: bool, all: Look) -> Rect {
    let mut list = vec![(format!("V{video_n}"), all)];
    if let Some(p) = part_n {
        list.push((format!("P{p}"), all));
    }
    halves(painter, at, &list, small)
}

/// A tag of one look, such as `P5` or `Part 5`, with its left edge centred on `at`, sized as
/// [`label`]. Returns where it went.
pub fn tag(painter: &Painter, at: Pos2, text: &str, look: Look, small: bool) -> Rect {
    halves(painter, at, &[(text.to_owned(), look)], small)
}

/// How wide [`tag`] draws `text`.
pub fn tag_width(painter: &Painter, text: &str, small: bool) -> f32 {
    let font = if small { look::bold(11.0) } else { look::bold(12.0) };
    painter.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x + 8.0
}

/// How wide [`label`] draws.
pub fn label_width(painter: &Painter, video_n: usize, part_n: Option<usize>, small: bool) -> f32 {
    let font = if small { look::bold(11.0) } else { look::bold(12.0) };
    let mut w = painter.layout_no_wrap(format!("V{video_n}"), font.clone(), Color32::PLACEHOLDER).size().x + 8.0;
    if let Some(p) = part_n {
        w += painter.layout_no_wrap(format!("P{p}"), font, Color32::PLACEHOLDER).size().x + 8.0;
    }
    w
}

/// `V2-P4`, as the labels read.
pub fn name(video_n: usize, part_n: usize) -> String {
    format!("V{video_n}-P{part_n}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_colours_in_order() {
        assert_eq!(SEQUENCE[0], hex(0x00a9e0));
        assert_eq!(SEQUENCE[8], hex(0xffd500));
        assert_eq!(SEQUENCE[16], hex(0xe5007e));
        assert_eq!(SEQUENCE[23], hex(0x322026));
    }

    #[test]
    fn parts_step_five_colours() {
        assert_eq!(part(1), hex(0x00a9e0), "cyan");
        assert_eq!(part(2), hex(0x74dd7c), "green");
        assert_eq!(part(3), hex(0xfeaf42), "orange");
        assert_eq!(part(4), hex(0xf62768), "red pink");
        assert_eq!(part(25), part(1), "after 24 the colours start again");
        // 5 and 24 share no factor: the first 24 parts take all 24 colours
        let mut seen: Vec<Color32> = (1..=24).map(part).collect();
        seen.sort_by_key(|c| c.to_array());
        seen.dedup();
        assert_eq!(seen.len(), 24);
        assert_ne!(part(2), video(2), "V2-P2's two halves differ");
    }

    #[test]
    fn videos_step_seven_colours() {
        assert_eq!(video(1), SEQUENCE[0]);
        assert_eq!(video(2), SEQUENCE[7]);
        assert_eq!(video(3), SEQUENCE[14]);
        assert_eq!(video(4), SEQUENCE[21]);
        assert_eq!(video(5), SEQUENCE[4]);
        // 7 and 24 share no factor: the first 24 videos take all 24 colours
        let mut seen: Vec<Color32> = (1..=24).map(video).collect();
        seen.sort_by_key(|c| c.to_array());
        seen.dedup();
        assert_eq!(seen.len(), 24);
    }

    #[test]
    fn label_text_reads_on_every_colour() {
        for c in SEQUENCE {
            let r = contrast(ink(c), c);
            assert!(r >= 4.5, "{c:?}: {r:.2}:1");
        }
        assert_eq!(ink(SEQUENCE[16]), Color32::BLACK, "magenta takes black text, as on the map");
        assert_eq!(ink(SEQUENCE[17]), Color32::WHITE);
    }

    #[test]
    fn faded_labels_still_read() {
        for p in [look::LIGHT, look::DARK] {
            for c in SEQUENCE {
                let faded = c.lerp_to_gamma(p.tint, FADE);
                let r = contrast(ink(faded), faded);
                assert!(r >= 4.5, "{c:?} faded in the {} theme: {r:.2}:1", if p.dark { "dark" } else { "light" });
            }
        }
    }

    #[test]
    fn names_read_as_the_labels() {
        assert_eq!(name(2, 4), "V2-P4");
    }
}
