//! The caution tape: one row under the toolbar for what the join needs the person to know (a part
//! that does not match, parts recorded at different frame rates). It is the owner's notice from
//! citizendata.download (`docs/styles/notice.css`): its colours, border, scan lines, stripes moving
//! to the right, outlined NOTICE and uppercase text on one plate in the middle, and a close x in the
//! corner. It looks the same in both themes. The stripes stand still when Windows' animations are
//! off.

use std::time::Duration;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, Rect, Role, Sense, Stroke, StrokeKind, TextFormat, Ui, WidgetInfo, pos2, vec2};

use crate::look::{self, Icon};

pub const HEIGHT: f32 = 40.0;

const LINE: Color32 = Color32::from_rgb(0xff, 0x8a, 0x5c);
const FILL: Color32 = Color32::from_rgba_unmultiplied_const(255, 106, 61, 115);
const TEXT: Color32 = Color32::from_rgb(0xff, 0xc6, 0xa8);
const PLATE: Color32 = Color32::from_rgba_unmultiplied_const(20, 8, 5, 245);
const BAND: Color32 = Color32::from_rgba_unmultiplied_const(22, 7, 3, 204);
const SCAN: Color32 = Color32::from_rgba_unmultiplied_const(255, 106, 61, 18);
/// The word's fill, rgba(255, 106, 61, .28) over the plate.
const WORD: Color32 = Color32::from_rgb(86, 35, 21);
/// One stripe and the gap after it, along the tape; a full cycle of the motion.
const PERIOD: f32 = 40.0;
const CYCLE: f64 = 1.4;

/// What the person did with the tape.
pub struct Tape {
    pub clicked: bool,
    pub closed: bool,
}

/// A stripe leaning right at 45°, `w` wide along the tape, from `x` at its bottom.
fn stripe(painter: &egui::Painter, x: f32, w: f32, top: f32, bottom: f32, color: Color32) {
    let h = bottom - top;
    painter.add(egui::Shape::convex_polygon(vec![pos2(x, bottom), pos2(x + w, bottom), pos2(x + w + h, top), pos2(x + h, top)], color, Stroke::NONE));
}

fn spaced(text: &str, size: f32, bold: bool, spacing: f32, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = if bold { look::bold(size) } else { look::semibold(size) };
    job.append(text, 0.0, TextFormat { font_id: font, color: Color32::PLACEHOLDER, extra_letter_spacing: spacing, ..Default::default() });
    job.wrap = TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    job
}

/// The tape across `ui`, saying `text`; `name` is what a screen reader hears for it (the text and
/// what choosing it does).
pub fn show(ui: &mut Ui, text: &str, name: &str, moving: bool) -> Tape {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    look::element(ui, "tape", name, &response, true);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, BAND);
    let (top, bottom) = (rect.top() + 2.0, rect.bottom() - 2.0);
    let mut y = top;
    while y < bottom {
        painter.hline(rect.x_range(), y + 0.5, Stroke::new(1.0, SCAN));
        y += 3.0;
    }
    // the stripes: an edge line, the fill, an edge line, then the gap
    let phase = if moving { ((ui.input(|i| i.time) % CYCLE) / CYCLE) as f32 * PERIOD } else { 0.0 };
    let mut x = rect.left() - (bottom - top) - PERIOD + phase;
    while x < rect.right() {
        stripe(&painter, x, 2.0, top, bottom, LINE);
        stripe(&painter, x + 2.0, 18.0, top, bottom, FILL);
        stripe(&painter, x + 20.0, 2.0, top, bottom, LINE);
        x += PERIOD;
    }
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), top)), 0.0, LINE);
    painter.rect_filled(Rect::from_min_max(pos2(rect.left(), bottom), rect.max), 0.0, LINE);

    // the plate: the outlined word and the text, kept clear of the x
    let word = ui.painter().layout_job(spaced(&crate::t!("tape-word"), 20.0, true, 3.0, f32::INFINITY));
    let room = (rect.width() - 80.0 - word.size().x - 16.0 - 24.0).max(40.0);
    let said = ui.painter().layout_job(spaced(&text.to_uppercase(), 13.0, true, 1.5, room));
    let size = vec2(12.0 + word.size().x + 16.0 + said.size().x + 12.0, 32.0);
    let plate = Rect::from_center_size(rect.center(), size);
    painter.rect_filled(plate, 0.0, PLATE);
    let at = pos2(plate.left() + 12.0, plate.center().y - word.size().y / 2.0);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        painter.galley(at + vec2(dx, dy), word.clone(), LINE);
    }
    painter.galley(at, word.clone(), WORD);
    painter.galley(pos2(at.x + word.size().x + 16.0, plate.center().y - said.size().y / 2.0), said, TEXT);
    if response.has_focus() {
        painter.rect_stroke(rect.shrink(4.0), 0.0, Stroke::new(2.0, TEXT), StrokeKind::Inside);
    }

    // the x: a small plate of the tape's own colours in its corner
    let x_rect = Rect::from_min_size(pos2(rect.right() - 32.0, rect.top() + 8.0), vec2(24.0, 24.0));
    let x = ui.interact(x_rect, response.id.with("hide"), Sense::click());
    let hide = crate::t!("tape-hide");
    x.widget_info(|| WidgetInfo::labeled(Role::Button, true, &hide));
    look::element(ui, "tape.hide", hide.as_str(), &x, true);
    painter.rect_filled(x_rect, 0.0, PLATE);
    painter.rect_stroke(x_rect, 0.0, Stroke::new(1.0, if x.hovered() { TEXT } else { LINE }), StrokeKind::Inside);
    look::icon(&painter, Icon::Close, x_rect.center(), 14.0, if x.hovered() { Color32::WHITE } else { TEXT });
    if x.has_focus() {
        ui.painter().rect_stroke(x_rect.expand(2.0), 0.0, Stroke::new(2.0, TEXT), StrokeKind::Outside);
    }
    let x = x.on_hover_text(hide);
    if moving {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
    Tape { clicked: response.clicked(), closed: x.clicked() }
}
