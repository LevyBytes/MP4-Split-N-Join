//! The painted controls: buttons, the Keep toggle, segmented choices, links, the caution hatch and
//! text, and the elements each control notes for agents.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one solid action per screen.
    Primary,
    /// Raised, with a 1 px border.
    Secondary,
    /// Raised, with a 2 px ink border: the most frequent action.
    Strong,
    /// No border: the label is the control.
    Quiet,
    /// A round 40 px button (play).
    Round,
}

/// A control as agents see it (`ui_elements`) and press it (`ui_click`): a stable id, its name
/// and where it is, as the last frame drew it.
#[derive(Clone, Debug)]
pub struct Element {
    pub id: String,
    pub label: String,
    pub rect: Rect,
    pub enabled: bool,
}

pub(super) fn elements_id() -> Id {
    Id::unique("agent elements")
}

/// Note control `id` (named `label`) where `response` drew it, when it is on screen.
pub fn element(ui: &Ui, id: impl Into<String>, label: impl Into<String>, response: &Response, enabled: bool) {
    element_rect(ui, id, label, response.rect, enabled);
}

/// [`element`] for a part of a control drawn at `rect` (a block on the join timeline).
pub fn element_rect(ui: &Ui, id: impl Into<String>, label: impl Into<String>, rect: Rect, enabled: bool) {
    let rect = rect.intersect(ui.clip_rect());
    if !rect.is_positive() || !ui.is_visible() {
        return;
    }
    let e = Element { id: id.into(), label: label.into(), rect, enabled };
    ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Vec<Element>>(elements_id()).push(e));
}

/// The controls noted since the last call (the frame before), in the order they were drawn.
pub fn take_elements(ctx: &egui::Context) -> Vec<Element> {
    ctx.data_mut(|d| d.remove_temp::<Vec<Element>>(elements_id())).unwrap_or_default()
}

pub struct Button<'a> {
    /// The stable id agents know it by.
    pub id: Option<&'a str>,
    pub kind: Kind,
    pub label: &'a str,
    pub icon: Option<Icon>,
    /// A key hint drawn inside the button.
    pub key: Option<&'a str>,
    /// The name for screen readers when it differs from the label (icon only buttons).
    pub name: Option<&'a str>,
    pub enabled: bool,
    /// Draw the label in 13 px semibold.
    pub strong_text: bool,
}

impl<'a> Button<'a> {
    pub fn new(kind: Kind, label: &'a str) -> Self {
        Button { id: None, kind, label, icon: None, key: None, name: None, enabled: true, strong_text: matches!(kind, Kind::Primary | Kind::Strong) }
    }
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn key(mut self, key: &'a str) -> Self {
        self.key = Some(key);
        self
    }
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let p = palette(ui);
        let font = if self.strong_text { semibold(13.0) } else { regular(13.0) };
        let galley = (!self.label.is_empty()).then(|| ui.painter().layout_no_wrap(self.label.to_owned(), font, Color32::PLACEHOLDER));
        // no key drawn on a touch screen, where there is seldom a keyboard
        let key = self.key.filter(|_| !crate::language::TOUCH).map(|k| ui.painter().layout_no_wrap(k.to_owned(), mono(11.0), Color32::PLACEHOLDER));
        let height = match self.kind {
            Kind::Strong => 36.0,
            Kind::Round => 40.0,
            _ => 32.0,
        };
        let pad = match self.kind {
            Kind::Primary => 16.0,
            _ => 12.0,
        };
        let mut content = 0.0;
        if self.icon.is_some() {
            content += 16.0;
        }
        if let Some(g) = &galley {
            content += g.size().x + if self.icon.is_some() { 8.0 } else { 0.0 };
        }
        if let Some(k) = &key {
            content += 8.0 + k.size().x + 8.0;
        }
        let width = if galley.is_none() && key.is_none() { height } else { content + 2.0 * pad };
        let sense = if self.enabled { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
        let name = self.name.unwrap_or(self.label).to_owned();
        let enabled = self.enabled;
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &name));
        if let Some(id) = self.id {
            element(ui, id, &name, &response, enabled);
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let painter = ui.painter();
        let radius = if self.kind == Kind::Round { height / 2.0 } else { 6.0 };
        let down = response.is_pointer_button_down_on();
        let hovered = response.hovered() && enabled;
        let (fill, stroke, ink) = match self.kind {
            Kind::Primary if !enabled => (p.tint, Stroke::NONE, p.muted),
            Kind::Primary => (if hovered { darker(p.brand, 0.9) } else { p.brand }, Stroke::NONE, p.brand_ink),
            Kind::Strong => (
                if down {
                    p.selected
                } else if hovered {
                    p.tint
                } else {
                    p.raised
                },
                Stroke::new(2.0, p.ink),
                p.ink,
            ),
            Kind::Quiet => (
                if down {
                    p.selected
                } else if hovered {
                    p.hover
                } else {
                    Color32::TRANSPARENT
                },
                Stroke::NONE,
                p.ink,
            ),
            Kind::Secondary | Kind::Round => (
                if down {
                    p.selected
                } else if hovered {
                    p.tint
                } else {
                    p.raised
                },
                Stroke::new(1.0, p.control_line),
                p.ink,
            ),
        };
        let ink = if enabled { ink } else { p.muted };
        painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
        let mut x = rect.center().x - content / 2.0;
        if galley.is_none() && key.is_none() {
            x = rect.center().x - 8.0;
        }
        if let Some(i) = self.icon {
            let size = if self.kind == Kind::Round { 18.0 } else { 16.0 };
            icon(painter, i, pos2(x + 8.0, rect.center().y), size, ink);
            x += 16.0 + 8.0;
        }
        if let Some(g) = galley {
            let w = g.size().x;
            painter.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
            x += w + 8.0;
        }
        if let Some(k) = key {
            let on_brand = self.kind == Kind::Primary && enabled;
            let box_rect = Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(k.size().x + 8.0, 16.0));
            let (border, text, bg) = if on_brand { (Color32::from_rgba_unmultiplied(255, 255, 255, 178), p.brand_ink, Color32::TRANSPARENT) } else { (p.control_line, p.muted, p.surface) };
            painter.rect(box_rect, 4.0, bg, Stroke::new(1.0, border), StrokeKind::Inside);
            painter.galley(pos2(box_rect.left() + 4.0, box_rect.center().y - k.size().y / 2.0), k, text);
        }
        focus_ring(ui, &response, rect, radius);
        response
    }
}

/// 2 px in the focus colour, 2 px away from the control, so it never sits on the control's fill.
pub fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        let p = palette(ui);
        ui.painter().rect_stroke(rect.expand(3.0), radius + 3.0, Stroke::new(2.0, p.focus), StrokeKind::Middle);
    }
}

pub(super) fn darker(c: Color32, f: f32) -> Color32 {
    Color32::from_rgb((f32::from(c.r()) * f) as u8, (f32::from(c.g()) * f) as u8, (f32::from(c.b()) * f) as u8)
}

/// Keep or Skip for one part, at `rect` (72 by 28). The word and the check mark carry the state.
pub fn keep_toggle(ui: &mut Ui, rect: Rect, id: Id, kept: bool, name: &str) -> Response {
    let p = palette(ui);
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, kept, name));
    let hovered = response.hovered();
    let painter = ui.painter();
    let (fill, border, ink) = if kept { (p.selected, p.accent, p.ink) } else { (if hovered { p.hover } else { Color32::TRANSPARENT }, p.control_line, p.muted) };
    painter.rect(rect, 14.0, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    let label = if kept { crate::t!("keep") } else { crate::t!("skip") };
    let g = painter.layout_no_wrap(label, semibold(12.0), ink);
    let mut w = g.size().x;
    if kept {
        w += 12.0 + 4.0;
    }
    let mut x = rect.center().x - w / 2.0;
    if kept {
        icon(painter, Icon::Check, pos2(x + 6.0, rect.center().y), 12.0, p.accent);
        x += 16.0;
    }
    painter.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    focus_ring(ui, &response, rect, 14.0);
    response
}

/// Two or more choices side by side; returns the one clicked. The chosen one is shaded, bold and
/// underlined in the accent, with its words in ink.
pub fn segmented(ui: &mut Ui, id: Id, options: &[&str], chosen: usize, ids: &[&str]) -> Option<usize> {
    segmented_to(ui, id, options, chosen, 0.0, ids)
}

/// [`segmented`] at least `width` wide, the room shared out evenly between the choices. `ids` are
/// the choices' ids for agents.
pub fn segmented_to(ui: &mut Ui, id: Id, options: &[&str], chosen: usize, width: f32, ids: &[&str]) -> Option<usize> {
    let p = palette(ui);
    let galleys: Vec<_> = options.iter().enumerate().map(|(i, o)| ui.painter().layout_no_wrap((*o).to_owned(), if i == chosen { semibold(12.0) } else { regular(12.0) }, p.ink)).collect();
    let mut widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 16.0).collect();
    let spare = (width - widths.iter().sum::<f32>()) / widths.len().max(1) as f32;
    if spare > 0.0 {
        widths.iter_mut().for_each(|w| *w = (*w + spare).floor());
    }
    let (rect, _) = ui.allocate_exact_size(vec2(widths.iter().sum(), 28.0), Sense::hover());
    let mut clicked = None;
    let mut x = rect.left();
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 6.0, p.raised);
    for (i, (g, w)) in galleys.into_iter().zip(widths).enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        let response = ui.interact(r, id.with(i), Sense::click());
        let name = options[i];
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, i == chosen, name));
        if let Some(agent_id) = ids.get(i) {
            element(ui, *agent_id, name, &response, true);
        }
        let rounding = if i == 0 {
            CornerRadius { nw: 6, sw: 6, ne: 0, se: 0 }
        } else if x + w >= rect.right() - 0.5 {
            CornerRadius { nw: 0, sw: 0, ne: 6, se: 6 }
        } else {
            CornerRadius::ZERO
        };
        if i == chosen {
            painter.rect_filled(r, rounding, p.selected);
            painter.rect_filled(Rect::from_min_max(pos2(r.left(), r.bottom() - 2.0), r.max), 0.0, p.accent);
        } else if response.hovered() {
            painter.rect_filled(r, rounding, p.tint);
        }
        if i > 0 {
            painter.line_segment([pos2(r.left(), r.top()), pos2(r.left(), r.bottom())], Stroke::new(1.0, p.control_line));
        }
        painter.galley(pos2(r.center().x - g.size().x / 2.0, r.center().y - g.size().y / 2.0), g, p.ink);
        focus_ring(ui, &response, r, 6.0);
        if response.clicked() {
            clicked = Some(i);
        }
        x += w;
    }
    painter.rect_stroke(rect, 6.0, Stroke::new(1.0, p.control_line), StrokeKind::Inside);
    clicked
}

/// Underlined ink text, 24 px tall: links keep the accent for selection only.
pub fn link(ui: &mut Ui, text: &str, size: f32) -> Response {
    let p = palette(ui);
    let g = ui.painter().layout_no_wrap(text.to_owned(), semibold(size), p.ink);
    let (rect, response) = ui.allocate_exact_size(vec2(g.size().x, 24.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
    let top = rect.center().y - g.size().y / 2.0;
    let under = top + g.size().y;
    let width = g.size().x;
    ui.painter().galley(pos2(rect.left(), top), g, p.ink);
    ui.painter().line_segment([pos2(rect.left(), under), pos2(rect.left() + width, under)], Stroke::new(if response.hovered() { 2.0 } else { 1.0 }, p.ink));
    focus_ring(ui, &response, rect, 4.0);
    response
}

/// Diagonal stripes across `rect`: a skipped part. Its words say so as well.
pub fn hatch(painter: &egui::Painter, rect: Rect, color: Color32) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let h = rect.height();
    let mut x = rect.left() - h;
    while x < rect.right() {
        painter.line_segment([pos2(x, rect.bottom()), pos2(x + h, rect.top())], Stroke::new(1.5, color));
        x += 5.0;
    }
}

/// `stem` shortened from the middle so `suffix` (the part number) always shows.
pub fn fit_middle(ui: &Ui, stem: &str, suffix: &str, font: &FontId, width: f32) -> String {
    let measure = |s: &str| ui.painter().layout_no_wrap(s.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x;
    let whole = format!("{stem}{suffix}");
    if measure(&whole) <= width {
        return whole;
    }
    let chars: Vec<char> = stem.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect::<String>() + "…" + suffix;
        if measure(&candidate) <= width { lo = mid } else { hi = mid - 1 }
    }
    chars[..lo].iter().collect::<String>() + "…" + suffix
}

/// A small text drawn by the painter, returning where it went.
pub fn text(ui: &Ui, pos: Pos2, align: Align2, text: impl ToString, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, align, text, font, color)
}
