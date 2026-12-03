//! The look: two palettes, the fonts, and the painted controls the window is built from.
//!
//! Colours are the Kaizen prototype palette, measured in the design mockups: every text pair meets
//! WCAG 2 (4.5:1) and every border or mark someone needs to see reaches 3:1. Dark secondary text
//! is lifted to `#d5d6d6` so it also reaches APCA Lc 75 on every dark surface.
//! Sizes: 13 px text by default, 11 px at the least, targets at least 24 px, spacing in 4 px steps.
//!
//! - `look/icons.rs`: the icons.
//! - `look/controls.rs`: the painted controls.

use std::path::PathBuf;
use std::sync::Arc;

use egui::epaint::{CornerRadius, Shape};
use egui::{Align2, Color32, FontFamily, FontId, Id, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

mod access;
mod controls;
mod icons;

pub use access::{ReadingOrder, dialog, heard_when_moved, in_reading_order, time_field, timeline};
pub use controls::{Button, Element, Kind, element, element_rect, fit_middle, focus_ring, hatch, keep_toggle, link, segmented, segmented_to, take_elements, text};
pub use icons::{Icon, icon};

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub chrome: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub tint: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub control_line: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub focus: Color32,
    pub brand: Color32,
    pub brand_ink: Color32,
    pub attn: Color32,
    pub attn_soft: Color32,
    pub attn_line: Color32,
    pub video: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub const LIGHT: Palette = Palette {
    dark: false,
    chrome: hex(0xf2f1ec),
    surface: hex(0xfcfbf8),
    raised: hex(0xffffff),
    tint: hex(0xedebe4),
    // rgba(34, 38, 41, 0.06), premultiplied
    hover: Color32::from_rgba_premultiplied(2, 2, 2, 15),
    selected: hex(0xe1e9f6),
    line: hex(0xe2dfd6),
    line_strong: hex(0xcbc7bb),
    control_line: hex(0x898782),
    ink: hex(0x1f2326),
    muted: hex(0x565b5f),
    accent: hex(0x0a5fd1),
    focus: hex(0x0a5fd1),
    brand: hex(0x086ee5),
    brand_ink: hex(0xffffff),
    attn: hex(0x8b5500),
    attn_soft: hex(0xfaeadc),
    attn_line: hex(0xebcbb0),
    video: hex(0x0b0c0e),
};

pub const DARK: Palette = Palette {
    dark: true,
    chrome: hex(0x16181b),
    surface: hex(0x202327),
    raised: hex(0x2a2e33),
    tint: hex(0x2b2f35),
    // rgba(233, 231, 226, 0.07), premultiplied
    hover: Color32::from_rgba_premultiplied(16, 16, 16, 18),
    selected: hex(0x25364f),
    line: hex(0x34383f),
    line_strong: hex(0x484d55),
    control_line: hex(0x696d71),
    ink: hex(0xe9e7e2),
    muted: hex(0xd5d6d6),
    accent: hex(0x8fbaff),
    focus: hex(0x8fbaff),
    brand: hex(0x086ee5),
    brand_ink: hex(0xffffff),
    attn: hex(0xf0be6d),
    attn_soft: hex(0x3a2c1c),
    attn_line: hex(0x5e4a2c),
    video: hex(0x0b0c0e),
};

pub fn palette(ui: &Ui) -> &'static Palette {
    if ui.visuals().dark_mode { &DARK } else { &LIGHT }
}

// ---- fonts -----------------------------------------------------------------------------------

const SEMIBOLD: &str = "semibold";
const BOLD: &str = "bold";

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}
/// Fixed width digits for times, so numbers do not jump while playing: Cascadia Mono, the approved
/// mockups' monospace font.
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Windows' own fonts behind the built-in ones, as the approved mockups have them: Segoe UI, then
/// Segoe UI Symbol for symbols and emoji.
const FALLBACKS: [&str; 2] = ["segoeui.ttf", "seguisym.ttf"];
const ARABIC: &[u8] = include_bytes!("../assets/fonts/noto-sans-arabic/noto-sans-arabic.ttf");
const DEVANAGARI: &[u8] = include_bytes!("../assets/fonts/noto-sans-devanagari/noto-sans-devanagari.ttf");

/// The window's fonts. Built in, under the SIL Open Font License: Atkinson Hyperlegible Next for
/// text; Noto Sans Arabic, Noto Sans Devanagari and Noto Sans SC behind it for the language packs'
/// other scripts, drawn at each family's weight (Noto Sans SC as `build.rs` cut it to the packs'
/// characters); Cascadia Mono for times. Then, with `system`, Windows' fonts in [`FALLBACKS`],
/// read from its font folders when the window starts.
pub fn fonts(system: bool) -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::empty();
    let mut fallbacks = Vec::new();
    for file in FALLBACKS.iter().filter(|_| system) {
        if let Some(bytes) = system_font(file) {
            fonts.font_data.insert((*file).to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            fallbacks.push((*file).to_owned());
        }
    }
    let weights: [(FontFamily, u16, &'static [u8], &'static [u8]); 3] = [
        (FontFamily::Proportional, 400, include_bytes!("../assets/fonts/atkinson-hyperlegible-next/atkinson-hyperlegible-next-400.ttf"), include_bytes!(concat!(env!("OUT_DIR"), "/noto-sans-sc-400.ttf"))),
        (FontFamily::Name(SEMIBOLD.into()), 600, include_bytes!("../assets/fonts/atkinson-hyperlegible-next/atkinson-hyperlegible-next-600.ttf"), include_bytes!(concat!(env!("OUT_DIR"), "/noto-sans-sc-600.ttf"))),
        (FontFamily::Name(BOLD.into()), 700, include_bytes!("../assets/fonts/atkinson-hyperlegible-next/atkinson-hyperlegible-next-700.ttf"), include_bytes!(concat!(env!("OUT_DIR"), "/noto-sans-sc-700.ttf"))),
    ];
    let mut regular = Vec::new();
    for (family, weight, atkinson, chinese) in weights {
        // the other scripts sit on Atkinson's baseline, their rows as tall as their marks need
        let tweak = |variable: bool| egui::epaint::text::FontTweak { coords: if variable { egui::epaint::text::VariationCoords::new([(b"wght", f32::from(weight))]) } else { Default::default() }, fallback_align: egui::epaint::text::FallbackAlign::Baseline, ..Default::default() };
        let faces = [("atkinson", egui::FontData::from_static(atkinson)), ("noto-sans-arabic", egui::FontData::from_static(ARABIC).tweak(tweak(true))), ("noto-sans-devanagari", egui::FontData::from_static(DEVANAGARI).tweak(tweak(true))), ("noto-sans-sc", egui::FontData::from_static(chinese).tweak(tweak(false)))];
        let mut names = Vec::new();
        for (face, data) in faces {
            let name = format!("{face}-{weight}");
            fonts.font_data.insert(name.clone(), Arc::new(data));
            names.push(name);
        }
        if weight == 400 {
            regular = names.clone();
        }
        fonts.families.insert(family, names.into_iter().chain(fallbacks.iter().cloned()).collect());
    }
    let cascadia = egui::FontData::from_static(include_bytes!("../assets/fonts/cascadia-mono/cascadia-mono.ttf")).tweak(egui::epaint::text::FontTweak { coords: egui::epaint::text::VariationCoords::new([(b"wght", 400.0)]), ..Default::default() });
    fonts.font_data.insert("cascadia-mono".into(), Arc::new(cascadia));
    fonts.families.insert(FontFamily::Monospace, ["cascadia-mono".to_owned()].into_iter().chain(regular).chain(fallbacks).collect());
    fonts
}

/// The window's fonts ([`fonts`]), and for any character none of them has, the font the system
/// itself would use (DirectWrite's fallback on Windows, fontconfig's on Linux), such as for a file
/// name in another script.
pub fn install(ctx: &egui::Context) {
    // first, so the description is in reading order before any other plugin passes it on
    ctx.add_plugin(ReadingOrder);
    ctx.set_fonts(fonts(true));
    ctx.add_font_provider(Arc::new(egui_system_font_provider::SystemFontProvider::new()));
    ctx.set_visuals_of(egui::Theme::Light, visuals(&LIGHT));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&DARK));
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 4.0);
        s.spacing.button_padding = vec2(12.0, 4.0);
        s.spacing.interact_size.y = 28.0;
        s.text_styles.insert(egui::TextStyle::Body, regular(13.0));
        s.text_styles.insert(egui::TextStyle::Button, regular(13.0));
        s.text_styles.insert(egui::TextStyle::Small, regular(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, semibold(16.0));
        s.text_styles.insert(egui::TextStyle::Monospace, mono(13.0));
        // a touch screen selects no text: its labels are then text to screen readers, not buttons
        s.interaction.selectable_labels = !crate::language::TOUCH;
    });
}

/// A font file from the computer's font folders: Windows' own, then the one fonts installed for
/// this user alone go to. None when it is in neither.
fn system_font(file: &str) -> Option<Vec<u8>> {
    let windows = std::env::var_os("SystemRoot").or_else(|| std::env::var_os("windir")).map(|root| PathBuf::from(root).join("Fonts"));
    let user = std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
    windows.into_iter().chain(user).find_map(|folder| std::fs::read(folder.join(file)).ok())
}

/// egui's own widgets (text field, menus, dialogs, scroll bars) in the palette.
fn visuals(p: &Palette) -> egui::Visuals {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.surface;
    v.window_fill = p.raised;
    v.window_stroke = Stroke::new(1.0, p.line_strong);
    v.extreme_bg_color = p.raised;
    v.faint_bg_color = p.tint;
    v.code_bg_color = p.tint;
    v.hyperlink_color = p.ink;
    v.warn_fg_color = p.attn;
    v.error_fg_color = p.attn;
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(2.0, p.focus);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.ink);
    for (state, fill) in [(&mut w.inactive, p.raised), (&mut w.hovered, p.tint), (&mut w.active, p.selected), (&mut w.open, p.tint)] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, p.control_line);
        state.fg_stroke = Stroke::new(1.0, p.ink);
        state.corner_radius = CornerRadius::same(6);
        state.expansion = 0.0;
    }
    v
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    /// Each family's characters in the built-in fonts alone, and the fonts that have each.
    fn characters(families: &[FontFamily]) -> Vec<BTreeMap<char, Vec<String>>> {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts(false));
        // one frame loads the fonts; nothing draws it, so its texture updates are dropped
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        families.iter().map(|family| ctx.fonts_mut(|f| f.characters(family).clone())).collect()
    }

    #[test]
    fn every_character_of_every_language_pack_is_in_a_font_built_in_at_every_weight() {
        let families = [FontFamily::Proportional, FontFamily::Name(SEMIBOLD.into()), FontFamily::Name(BOLD.into())];
        for (family, have) in families.iter().zip(characters(&families)) {
            for (tag, text) in crate::language::PACKS {
                let missing: BTreeSet<char> = text.chars().filter(|c| !c.is_whitespace() && !c.is_control() && !have.contains_key(c)).collect();
                assert!(missing.is_empty(), "{tag}, {family:?}: no font built in has {missing:?}");
            }
        }
    }

    #[test]
    fn times_are_in_cascadia_mono_and_the_other_scripts_come_after_atkinson() {
        let [regular, mono] = <[_; 2]>::try_from(characters(&[FontFamily::Proportional, FontFamily::Monospace])).unwrap();
        for c in "0123456789:.-".chars() {
            assert_eq!(mono[&c].first().map(String::as_str), Some("cascadia-mono"), "{c}");
        }
        // Atkinson draws what it has; each script's font only what it lacks
        assert_eq!(regular[&'a'].first().map(String::as_str), Some("atkinson-400"));
        for (c, font) in [('ب', "noto-sans-arabic-400"), ('ह', "noto-sans-devanagari-400"), ('拆', "noto-sans-sc-400")] {
            assert_eq!(regular[&c].first().map(String::as_str), Some(font), "{c}");
        }
    }
}
