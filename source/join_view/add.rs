//! Add parts in Join Parts: each video's parts as buttons that keep their places, so a part added
//! stays where it was and shows it is in the join by its faded colours and a check mark.

use super::*;

/// What a click in Add parts asks for: a part added, or (by its right click) taken out.
pub(super) enum AddAction {
    Add(Piece),
    Remove(Piece),
}

/// A video's parts as buttons that add them to the join, each with a plus; a part already in it
/// has its colours faded and a check mark instead (shape as well as colour), the same size, and
/// its right click takes it out; a part skipped in Split Parts is grey and cannot be added.
pub(super) fn add_row(ui: &mut egui::Ui, p: &Palette, v: &crate::video::Video, join: &crate::join::Join, idle: bool) -> Option<AddAction> {
    let mut action = None;
    let r = Frame::new().inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
        let chip = colours::label(ui.painter(), head.left_center(), v.number, None, false, p.ink);
        let (stem, ext) = v.stem_and_ext();
        let name = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::regular(12.0), (head.right() - chip.right() - 8.0).max(8.0));
        ui.painter().text(pos2(chip.right() + 8.0, head.center().y), Align2::LEFT_CENTER, name, look::regular(12.0), p.ink);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for (k, row) in v.parts().iter().enumerate() {
                let part = k + 1;
                let label = colours::name(v.number, part);
                let used = join.contains(v.number, row.start, row.end);
                let can = idle && row.kept;
                // the label, then room for the plus or the check
                let w = colours::label_width(ui.painter(), v.number, Some(part), false) + 10.0 + 16.0;
                let (r, response) = ui.allocate_exact_size(vec2(w, 28.0), if can { Sense::click() } else { Sense::hover() });
                let length = v.fmt(row.end - row.start);
                let name = if !row.kept {
                    t!("add-name-skipped", label = label.as_str(), length = length)
                } else if used {
                    t!("add-name-used", label = label.as_str(), length = length)
                } else {
                    t!("add-name", label = label.as_str(), length = length)
                };
                response.widget_info(|| WidgetInfo::labeled(Role::Button, can, &name));
                look::element(ui, format!("join.add.{label}"), &name, &response, can);
                let painter = ui.painter();
                if !row.kept {
                    painter.rect_stroke(r, 6.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
                    colours::label_in(painter, pos2(r.left() + 5.0, r.center().y), v.number, Some(part), false, colours::grey(p));
                    response.on_hover_text(t!("add-skipped-tip", label = label.as_str()));
                    continue;
                }
                let mark = pos2(r.right() - 12.0, r.center().y);
                if used {
                    painter.rect(r, 6.0, p.tint, Stroke::new(1.0, p.line), StrokeKind::Inside);
                    if response.hovered() && idle {
                        painter.rect_filled(r, 6.0, p.hover);
                    }
                    colours::label_faded(painter, pos2(r.left() + 5.0, r.center().y), v.number, part, false, p.tint, p.control_line);
                    look::icon(painter, Icon::Check, mark, 14.0, p.accent);
                } else {
                    painter.rect(r, 6.0, if response.hovered() && idle { p.tint } else { p.raised }, Stroke::new(1.0, p.control_line), StrokeKind::Inside);
                    colours::label(painter, pos2(r.left() + 5.0, r.center().y), v.number, Some(part), false, p.ink);
                    look::icon(painter, Icon::Plus, mark, 12.0, p.muted);
                }
                look::focus_ring(ui, &response, r, 6.0);
                let piece = Piece { video: v.number, part, start: row.start, end: row.end, frame: v.movie.timeline.frame_length() };
                if used && idle {
                    response.context_menu(|ui| {
                        let text = t!("join-row-remove-name", label = label.as_str());
                        let r = ui.button(text.as_str());
                        look::element(ui, format!("join.add.{label}.remove"), &text, &r, true);
                        if r.clicked() {
                            action = Some(AddAction::Remove(piece));
                            ui.close();
                        }
                    });
                }
                if response.on_hover_text(format!("{} – {}", v.fmt(row.start), v.fmt(row.end))).clicked() {
                    action = Some(AddAction::Add(piece));
                }
            }
        });
    });
    ui.painter().hline(r.response.rect.x_range(), r.response.rect.bottom() - 0.5, Stroke::new(1.0, p.line));
    action
}
