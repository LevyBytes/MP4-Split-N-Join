//! The toolbar: Open, a tab for each video, an export's progress, Export and the More menu.

use super::*;

impl App {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let more = Button::new(Kind::Quiet, "").id("menu.more").icon(Icon::More).name(&t!("toolbar-more")).show(ui).on_hover_text(t!("toolbar-more-tip"));
                egui::Popup::menu(&more).show(|ui| self.more_menu(ui, p));
                if self.job.as_ref().is_some_and(|j| j.began.elapsed() >= PROGRESS_AFTER) {
                    if Button::new(Kind::Secondary, &t!("export-cancel")).id("export.cancel").name(&t!("export-cancel-name")).show(ui).on_hover_text(t!("key-esc")).clicked() {
                        self.press(Command::ExportCancel);
                    }
                    self.progress(ui, p);
                } else {
                    self.export_button(ui);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let open = Button::new(Kind::Secondary, &t!("toolbar-open")).id("file.open").icon(Icon::Folder).name(&t!("toolbar-open-name")).enabled(self.job.is_none()).show(ui).on_hover_text(t!("toolbar-open-tip"));
                    if open.clicked() {
                        self.open_dialog();
                    }
                    if !self.videos.is_empty() {
                        self.tab_row(ui, p);
                    }
                });
            });
        });
    }

    pub(super) fn export_button(&mut self, ui: &mut egui::Ui) {
        let (label, ready, tip) = match self.mode {
            Mode::Split => {
                let kept = self.video().map_or(0, |v| v.rows().iter().filter(|r| r.kept).count());
                let label = t!("export-parts", count = kept);
                let ready = self.job.is_none() && kept > 0;
                let folder = self.output_folder(self.video()).map(|f| crate::files::shown(&f)).unwrap_or_default();
                let tip = if ready {
                    t!("export-split-tip", folder = folder)
                } else if self.videos.is_empty() {
                    t!("export-tip-open")
                } else if self.job.is_some() {
                    t!("export-tip-busy")
                } else {
                    t!("export-tip-keep")
                };
                (label, ready, tip)
            }
            Mode::Join => {
                let mismatch = self.join_mismatches().iter().any(Option::is_some);
                let ready = self.job.is_none() && !self.join.is_empty() && !mismatch;
                let tip = if self.join.is_empty() {
                    t!("export-tip-add")
                } else if mismatch {
                    t!("export-tip-mismatch")
                } else if self.job.is_some() {
                    t!("export-tip-busy")
                } else {
                    t!("export-join-tip", file = crate::files::shown(&self.join_file()))
                };
                (t!("export-join"), ready, tip)
            }
        };
        // a disabled look::Button only senses hover, so egui shows its ordinary hover text
        let r = Button::new(Kind::Primary, &label).id("export").icon(Icon::Export).enabled(ready).show(ui).on_hover_text(tip);
        if r.clicked() {
            self.export();
        }
    }

    /// A tab for each open video, with a scroll bar under them.
    pub(super) fn tab_row(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        let row = Rect::from_min_size(rect.min, vec2(rect.width(), 40.0));
        let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 8.0), rect.max);
        let n = self.videos.len() as f32;
        let content = n * TAB_WIDTH + (n - 1.0).max(0.0) * TAB_GAP;
        let max_scroll = (content - row.width()).max(0.0);
        if ui.rect_contains_pointer(rect) {
            let d = ui.input(|i| i.smooth_scroll_delta);
            let delta = if d.x.abs() > d.y.abs() { d.x } else { d.y };
            self.tab_scroll -= delta;
        }
        if let Some(i) = self.show_tab.take() {
            let left = i as f32 * (TAB_WIDTH + TAB_GAP);
            if left < self.tab_scroll {
                self.tab_scroll = left;
            } else if left + TAB_WIDTH > self.tab_scroll + row.width() {
                self.tab_scroll = left + TAB_WIDTH - row.width();
            }
        }
        self.tab_scroll = self.tab_scroll.clamp(0.0, max_scroll);
        let painter = ui.painter_at(row);
        let mut activate = None;
        let mut close = None;
        for (i, v) in self.videos.iter().enumerate() {
            let x = row.left() + i as f32 * (TAB_WIDTH + TAB_GAP) - self.tab_scroll;
            let r = Rect::from_min_size(pos2(x, row.top()), vec2(TAB_WIDTH, 40.0));
            if !r.intersects(row) {
                continue;
            }
            let chosen = self.mode == Mode::Split && i == self.active;
            let close_rect = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(24.0, 24.0));
            let body = Rect::from_min_max(r.min, pos2(close_rect.left() - 4.0, r.bottom()));
            let name = v.name();
            let rb = ui.interact(body.intersect(row), Id::unique(("tab", v.number)), Sense::click());
            let tab_name = format!("V{} {name}", v.number);
            rb.widget_info(|| WidgetInfo::selected(Role::Tab, true, chosen, &tab_name));
            // a tab is selected, not checked as egui gives it (TalkBack reads "checked")
            ui.ctx().accesskit_node_builder(rb.id, |n| {
                n.clear_toggled();
                n.set_selected(chosen);
            });
            let rc = ui.interact(close_rect.intersect(row), Id::unique(("tab-close", v.number)), Sense::click());
            let close_name = t!("tab-close-name", number = v.number);
            rc.widget_info(|| WidgetInfo::labeled(Role::Button, true, &close_name));
            look::element(ui, format!("tabs.V{}", v.number), &tab_name, &rb, true);
            look::element(ui, format!("tabs.V{}.close", v.number), &close_name, &rc, self.job.is_none());
            if chosen {
                painter.rect(r, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, p.surface, Stroke::new(1.0, p.line), StrokeKind::Inside);
                painter.rect_filled(Rect::from_min_max(pos2(r.left(), r.bottom() - 2.0), r.max), 0.0, p.accent);
            } else if rb.hovered() {
                painter.rect_filled(r, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, p.hover);
            }
            let chip = colours::label(&painter, pos2(r.left() + 8.0, r.center().y), v.number, None, false, p.ink);
            let left = chip.right() + 8.0;
            let width = (body.right() - left).max(8.0);
            let (stem, ext) = v.stem_and_ext();
            let shown = look::fit_middle(ui, &stem, &format!(".{ext}"), &look::semibold(13.0), width);
            painter.text(pos2(left, r.top() + 4.0), Align2::LEFT_TOP, shown, look::semibold(13.0), p.ink);
            let error = v.player.error();
            let (facts, color) = match &error {
                Some(e) => (t!("tab-error", error = e.to_string()), p.attn),
                None => (t!("video-short", height = v.movie.height, rate = v.fps_text(), length = clock(v.duration())), p.muted),
            };
            let facts = look::fit_middle(ui, &facts, "", &look::regular(11.0), width);
            painter.text(pos2(left, r.top() + 21.0), Align2::LEFT_TOP, facts, look::regular(11.0), color);
            if rc.hovered() {
                painter.rect_filled(close_rect, 4.0, p.hover);
            }
            look::icon(&painter, Icon::Close, close_rect.center(), 14.0, if rc.hovered() { p.ink } else { p.muted });
            let decoding = if matches!(self.decoding, Decoding::Hardware(_)) { t!("decoding-gpu") } else { t!("decoding-cpu") };
            let full = format!("{name}\n{} · {decoding}", v.facts());
            look::focus_ring(ui, &rb, body.shrink(2.0), 4.0);
            if rb.on_hover_text(full).clicked() {
                activate = Some(i);
            }
            if rc.on_hover_text(t!("tab-close-tip")).clicked() {
                close = Some(i);
            }
        }
        if max_scroll > 0.0 {
            let response = ui.interact(bar, Id::unique("tab-scroll"), Sense::click_and_drag());
            let name = t!("tabs-scroll");
            response.widget_info(|| WidgetInfo::labeled(Role::ScrollBar, true, &name));
            look::element(ui, "tabs.scroll", &name, &response, true);
            ui.painter().rect_filled(bar, 4.0, p.tint);
            let thumb_w = (bar.width() * row.width() / content).max(24.0);
            let tx = bar.left() + (bar.width() - thumb_w) * (self.tab_scroll / max_scroll);
            ui.painter().rect_filled(Rect::from_min_size(pos2(tx, bar.top()), vec2(thumb_w, bar.height())), 4.0, p.muted);
            if let Some(pt) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked()) {
                let f = ((pt.x - bar.left() - thumb_w / 2.0) / (bar.width() - thumb_w).max(1.0)).clamp(0.0, 1.0);
                self.tab_scroll = f * max_scroll;
            }
        }
        if let Some(i) = close {
            self.close_tab(i);
        } else if let Some(i) = activate {
            self.press(Command::VideoSelect { video: self.videos[i].number });
        }
    }

    /// Count, percent and time elapsed: no time remaining, which frustrates more (Tan and Nov 2026).
    pub(super) fn progress(&self, ui: &mut egui::Ui, p: &Palette) {
        let Some(job) = &self.job else { return };
        let fraction = job.progress.fraction().clamp(0.0, 1.0);
        let current = job.progress.current.lock().map(|c| c.clone()).unwrap_or_default();
        let index = job.files.iter().position(|f| *f == current).map_or(1, |i| i + 1);
        let elapsed = job.began.elapsed().as_secs();
        let (rect, response) = ui.allocate_exact_size(vec2(248.0, 32.0), Sense::hover());
        let label = match job.kind {
            JobKind::Split => t!("progress-part", index = index, count = job.files.len()),
            JobKind::Join => t!("progress-join"),
        };
        let percent = (fraction * 100.0).round() as u32;
        look::text(ui, rect.left_top(), Align2::LEFT_TOP, &label, look::regular(12.0), p.ink);
        look::text(ui, rect.right_top(), Align2::RIGHT_TOP, t!("progress-elapsed", percent = percent, time = format!("{}:{:02}", elapsed / 60, elapsed % 60)), look::mono(12.0), p.muted);
        let bar = Rect::from_min_size(pos2(rect.left(), rect.bottom() - 8.0), vec2(rect.width(), 8.0));
        ui.painter().rect(bar, 4.0, p.chrome, Stroke::new(1.0, p.control_line), StrokeKind::Inside);
        let fill = Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height()));
        ui.painter().rect_filled(fill, 4.0, p.brand);
        response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, t!("progress-name", label = label.as_str(), percent = percent)));
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }

    pub(super) fn more_menu(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.set_min_width(200.0);
        ui.label(RichText::new(t!("menu-theme")).font(look::semibold(12.0)).color(p.muted));
        let mut choice = self.settings.theme;
        let follow = if cfg!(windows) { t!("menu-follow-windows") } else { t!("menu-follow-system") };
        for (theme, label, id) in [(ThemeChoice::System, follow, "theme.system"), (ThemeChoice::Light, t!("theme-light"), "theme.light"), (ThemeChoice::Dark, t!("theme-dark"), "theme.dark")] {
            let r = ui.radio_value(&mut choice, theme, &label);
            look::element(ui, id, label, &r, true);
        }
        if choice != self.settings.theme {
            self.settings.theme = choice;
            ui.ctx().set_theme(choice.preference());
        }
        ui.separator();
        // the languages in a dialog of their own, so the menu stays short
        let label = t!("menu-language-open");
        let languages = ui.button(&label);
        look::element(ui, "menu.language", label, &languages, true);
        if languages.clicked() {
            self.dialog = Dialog::Language;
            ui.close();
        }
        ui.separator();
        // off at first: nothing is written beside the program until it is turned on; turned on, the
        // file is written at once, with the session as it is
        let mut remember = self.settings.remember;
        let label = t!("menu-remember");
        let r = ui.checkbox(&mut remember, &label).on_hover_text(t!("menu-remember-tip"));
        look::element(ui, "menu.remember", label, &r, true);
        if remember != self.settings.remember {
            self.settings.window = self.place;
            self.settings.session = self.session();
            if let Err(e) = self.settings.set_remember(remember) {
                self.dialog = Dialog::Message { title: t!("menu-remember-failed"), text: e };
            }
        }
        let idle = self.job.is_none();
        let label = t!("menu-export-session");
        let can = idle && !self.videos.is_empty();
        let export = ui.add_enabled(can, egui::Button::new(&label));
        look::element(ui, "menu.export_session", label, &export, can);
        if export.clicked() {
            ui.close();
            self.export_session_dialog();
        }
        let label = t!("menu-import-session");
        let import = ui.add_enabled(idle, egui::Button::new(&label));
        look::element(ui, "menu.import_session", label, &import, idle);
        if import.clicked() {
            ui.close();
            self.import_session_dialog();
        }
        ui.separator();
        // Windows and Linux ask GitHub only now, and only for its latest release; on Android, which
        // Google Play updates, the app's Play page opens instead
        let label = t!("menu-updates");
        let updates = ui.button(&label);
        look::element(ui, "menu.updates", label, &updates, true);
        if updates.clicked() {
            #[cfg(not(target_os = "android"))]
            {
                self.dialog = Dialog::Updates(crate::updates::start(ui.ctx()));
            }
            #[cfg(target_os = "android")]
            ui.ctx().open_url(egui::OpenUrl::new_tab(crate::updates::PLAY_PAGE));
            ui.close();
        }
        let label = t!("menu-keys");
        let keys = ui.button(&label);
        look::element(ui, "menu.keys", label, &keys, true);
        if keys.clicked() {
            self.dialog = Dialog::Keys;
            ui.close();
        }
        let label = t!("menu-about");
        let about = ui.button(&label);
        look::element(ui, "menu.about", label, &about, true);
        if about.clicked() {
            self.dialog = Dialog::About;
            ui.close();
        }
    }
}

/// An export shows its progress only once it has taken this long (it is usually done sooner).
pub(super) const PROGRESS_AFTER: Duration = Duration::from_secs(1);
/// A tab's width, and the room between tabs.
pub(super) const TAB_WIDTH: f32 = 228.0;
pub(super) const TAB_GAP: f32 = 4.0;
