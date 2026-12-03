//! The dialogs: Keys, About, the licences built into the program, Language, Check for updates,
//! messages, and on Android the questions with Yes and No.

use super::*;

impl App {
    pub(super) fn dialogs(&mut self, ctx: &egui::Context, p: &Palette) {
        let mut close = false;
        #[cfg(target_os = "android")]
        let mut answer: Option<bool> = None;
        let frame = Frame::new().fill(p.raised).stroke(Stroke::new(1.0, p.line_strong)).corner_radius(8).inner_margin(Margin::same(20));
        let modal = |id: &str, ctx: &egui::Context, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| -> bool {
            let mut ok = false;
            let r = egui::Modal::new(Id::unique(id)).frame(frame).show(ctx, |ui| {
                look::dialog(ui, title);
                ui.set_max_width(520.0);
                ui.label(RichText::new(title).font(look::semibold(16.0)).color(p.ink));
                ui.add_space(12.0);
                // a body taller than the window scrolls, so the title and OK stay on screen: the
                // window less the margins, the title and the OK row. That height is also its least,
                // so it does not take only the room below where the dialog was a frame ago, which
                // grew it over frames and moved the dialog after it was shown
                let most = (ctx.content_rect().height() - 180.0).max(160.0);
                egui::ScrollArea::vertical().id_salt(id).max_height(most).min_scrolled_height(most).show(ui, |ui| body(ui));
                ui.add_space(16.0);
                right_aligned(ui, |ui| {
                    if Button::new(Kind::Secondary, &t!("dialog-ok")).id("dialog.ok").show(ui).clicked() {
                        ok = true;
                    }
                });
            });
            ok || r.should_close()
        };
        match &self.dialog {
            Dialog::None => {}
            Dialog::Keys => {
                close = modal("keys", ctx, &t!("keys-title"), &mut |ui| {
                    egui::Grid::new("keys").num_columns(2).spacing([16.0, 8.0]).max_col_width(320.0).show(ui, |ui| {
                        for (k, what) in [
                            (t!("key-space"), t!("keys-play")),
                            (t!("key-left-right"), t!("keys-frame")),
                            (t!("key-shift-left-right"), t!("keys-second")),
                            (t!("key-wheel"), t!("keys-wheel")),
                            (t!("key-up-down"), t!("keys-jump")),
                            ("S".to_owned(), t!("keys-split")),
                            ("K".to_owned(), t!("keys-keep")),
                            ("J".to_owned(), t!("keys-mode")),
                            (t!("key-alt-left-right"), t!("keys-move")),
                            (t!("key-delete"), t!("keys-remove")),
                            (t!("key-ctrl-tab"), t!("keys-videos")),
                            (t!("key-ctrl-w"), t!("keys-close")),
                            (t!("key-esc"), t!("keys-cancel")),
                            (t!("key-ctrl-o"), t!("keys-open")),
                            (t!("key-alt-x"), t!("keys-quit")),
                        ] {
                            ui.label(RichText::new(k).font(look::mono(12.0)));
                            ui.label(what);
                            ui.end_row();
                        }
                    });
                });
            }
            Dialog::About => {
                let decoding = self.decoding.text();
                let mut licences = false;
                // a language written right to left starts About's lines at the right, and each row
                // of words and links runs leftward from there, so its sentences read in order
                let rtl = language::right_to_left();
                let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
                    if rtl {
                        right_aligned(ui, add);
                    } else {
                        ui.horizontal(add);
                    }
                };
                close = modal("about", ctx, &format!("{TITLE} {}", env!("CARGO_PKG_VERSION")), &mut |ui| {
                    ui.with_layout(Layout::top_down(if rtl { Align::Max } else { Align::Min }), |ui| {
                        ui.label(t!("about-summary"));
                        ui.add_space(6.0);
                        // the owner's words, as the README opens, with MP4Tools linked as there
                        about_paragraph(ui, &t!("about-story"), &[("MP4Tools", MP4TOOLS, "about.mp4tools")]);
                        ui.add_space(6.0);
                        row(ui, &mut |ui| {
                            ui.label(t!("about-source"));
                            about_link(ui, "about.github", REPOSITORY.trim_start_matches("https://"), REPOSITORY);
                        });
                        row(ui, &mut |ui| {
                            ui.label(t!("about-support"));
                            about_link(ui, "about.patreon", "Patreon", PATREON);
                            about_link(ui, "about.coffee", "Buy Me a Coffee", COFFEE);
                        });
                        ui.add_space(6.0);
                        about_paragraph(ui, &t!("about-built"), &[("FilmCraft", FILMCRAFT, "about.filmcraft"), ("craft-libs", CRAFT_LIBS, "about.craftlibs")]);
                        ui.label(t!("about-fonts"));
                        // "hardware (Media Foundation), …" on Windows, from FilmCraft's platform decoders
                        about_paragraph(ui, &t!("about-decoding", how = decoding.as_str()), &[("Media Foundation", MEDIA_FOUNDATION, "about.mediafoundation")]);
                        ui.add_space(6.0);
                        // the AGPL's Appropriate Legal Notices: the copyright, the licence and how to
                        // read it, no warranty and the right to share it (changed versions keep them)
                        ui.label(copyright());
                        row(ui, &mut |ui| {
                            ui.label(t!("about-licence"));
                            let label = t!("about-notices");
                            let r = look::link(ui, &label, 13.0);
                            look::element(ui, "about.licences", label, &r, true);
                            if r.clicked() {
                                licences = true;
                            }
                        });
                        ui.label(t!("about-warranty"));
                    });
                });
                if licences {
                    self.dialog = Dialog::Licences;
                    return;
                }
            }
            Dialog::Licences => {
                let lines = licence_lines();
                let mut ok = false;
                let r = egui::Modal::new(Id::unique("licences")).frame(frame).show(ctx, |ui| {
                    let title = t!("licences-title");
                    look::dialog(ui, &title);
                    ui.set_width(720.0);
                    ui.label(RichText::new(title).font(look::semibold(16.0)).color(p.ink));
                    ui.add_space(4.0);
                    ui.label(RichText::new(t!("licences-intro")).font(look::regular(12.0)).color(p.muted));
                    ui.add_space(12.0);
                    let row = 16.0;
                    Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.line)).corner_radius(6).inner_margin(Margin::same(8)).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        egui::ScrollArea::vertical().max_height(420.0).auto_shrink(false).show_rows(ui, row, lines.len(), |ui, range| {
                            for line in &lines[range] {
                                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::hover());
                                ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, line, look::mono(12.0), p.ink);
                            }
                        });
                    });
                    ui.add_space(16.0);
                    right_aligned(ui, |ui| {
                        if Button::new(Kind::Secondary, &t!("dialog-ok")).id("dialog.ok").show(ui).clicked() {
                            ok = true;
                        }
                    });
                });
                close = ok || r.should_close();
            }
            Dialog::Language => {
                // the system's language, or a pack by its own name for its language; a choice
                // takes effect at once, so the dialog shows in it
                let mut chosen = self.settings.language.clone();
                close = modal("language", ctx, &t!("menu-language"), &mut |ui| {
                    let system = if cfg!(windows) { t!("menu-language-windows") } else { t!("menu-language-system") };
                    let r = ui.radio_value(&mut chosen, None, &system);
                    look::element(ui, "language.system", system, &r, true);
                    for (tag, name) in language::available() {
                        let r = ui.radio_value(&mut chosen, Some(tag.to_owned()), &name);
                        look::element(ui, format!("language.{tag}"), name, &r, true);
                    }
                });
                if chosen != self.settings.language {
                    language::choose(chosen.as_deref());
                    self.settings.language = chosen;
                    self.title();
                }
            }
            Dialog::Updates(check) => {
                let answer = check.answer();
                let current = env!("CARGO_PKG_VERSION");
                close = modal("updates", ctx, &t!("updates-title"), &mut |ui| match &answer {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(t!("updates-checking"));
                        });
                    }
                    Some(crate::updates::Answer::Latest) => {
                        ui.label(t!("updates-latest", version = current));
                    }
                    Some(crate::updates::Answer::NoRelease) => {
                        ui.label(t!("updates-none"));
                    }
                    Some(crate::updates::Answer::Newer { version, page }) => {
                        ui.label(t!("updates-newer", version = version.as_str(), current = current));
                        about_link(ui, "updates.page", &t!("updates-open", version = version.as_str()), page);
                    }
                    Some(crate::updates::Answer::Failed(why)) => {
                        ui.label(t!("updates-failed", reason = why.as_str()));
                        about_link(ui, "updates.releases", &t!("updates-releases"), &format!("{REPOSITORY}/releases"));
                    }
                });
            }
            Dialog::Message { title, text } => {
                let (title, text) = (title.clone(), text.clone());
                close = modal("message", ctx, &title, &mut |ui| {
                    ui.label(text.as_str());
                });
            }
            #[cfg(target_os = "android")]
            Dialog::Confirm { title, text, .. } => {
                let (title, text) = (title.clone(), text.clone());
                let r = egui::Modal::new(Id::unique("confirm")).frame(frame).show(ctx, |ui| {
                    look::dialog(ui, &title);
                    ui.set_max_width(520.0);
                    ui.label(RichText::new(title.as_str()).font(look::semibold(16.0)).color(p.ink));
                    ui.add_space(12.0);
                    let most = (ctx.content_rect().height() - 180.0).max(160.0);
                    egui::ScrollArea::vertical().id_salt("confirm").max_height(most).show(ui, |ui| ui.label(text.as_str()));
                    ui.add_space(16.0);
                    right_aligned(ui, |ui| {
                        if Button::new(Kind::Primary, &t!("dialog-yes")).id("dialog.yes").show(ui).clicked() {
                            answer = Some(true);
                        }
                        if Button::new(Kind::Secondary, &t!("dialog-no")).id("dialog.no").show(ui).clicked() {
                            answer = Some(false);
                        }
                    });
                });
                if r.should_close() && answer.is_none() {
                    answer = Some(false);
                }
            }
        }
        if close {
            self.dialog = Dialog::None;
        }
        #[cfg(target_os = "android")]
        if let Some(yes) = answer
            && let Dialog::Confirm { then, .. } = std::mem::replace(&mut self.dialog, Dialog::None)
            && yes
        {
            self.go_on(then);
        }
    }
}

/// NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt, built in so every copy of the program carries
/// them; shown from About.
pub(super) const LICENCE_TEXT: &str = concat!(include_str!("../../NOTICE"), "\n", include_str!("../../LICENSE"), "\n\n", include_str!("../../THIRD_PARTY_NOTICES.txt"));

/// NOTICE's copyright line, shown in About (the exe's version information takes the same line).
pub(super) fn copyright() -> &'static str {
    include_str!("../../NOTICE").lines().next().unwrap_or_default().trim()
}

pub(super) fn licence_lines() -> &'static [String] {
    static LINES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LINES.get_or_init(|| wrap_lines(LICENCE_TEXT, 92))
}

/// Lines of at most `width` characters, broken at spaces where there is one.
pub(super) fn wrap_lines(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line;
        while rest.chars().count() > width {
            let limit = rest.char_indices().nth(width).map_or(rest.len(), |(i, _)| i);
            let cut = rest[..limit].rfind(' ').filter(|&i| i > 0).unwrap_or(limit);
            out.push(rest[..cut].to_owned());
            rest = rest[cut..].trim_start();
        }
        out.push(rest.to_owned());
    }
    out
}

/// A link in About that opens `url` in the browser when clicked, noted for agents as `id`.
pub(super) fn about_link(ui: &mut egui::Ui, id: &str, text: &str, url: &str) {
    let r = look::link(ui, text, 13.0).on_hover_text(url);
    look::element(ui, id, text, &r, true);
    if r.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
}

/// A paragraph of About with links in its text: each `(word, url, id)` links the first `word`,
/// underlined always and showing `url` on hover, as About's other links do, and noted for agents
/// as `id`. The words link in the order the text has them, which a translation may change; a word
/// not in the text is left plain. The paragraph is laid out whole, so Arabic reads from the right
/// across its links, and each link is where its word was drawn.
pub(super) fn about_paragraph(ui: &mut egui::Ui, text: &str, links: &[(&str, &str, &str)]) {
    let font = egui::FontSelection::Default.resolve(ui.style());
    let plain = egui::TextFormat::simple(font.clone(), ui.visuals().text_color());
    let colour = ui.visuals().hyperlink_color;
    let linked = egui::TextFormat { underline: Stroke::new(1.0, colour), ..egui::TextFormat::simple(font, colour) };
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    // each link with the characters of the text its word is
    let mut found = Vec::new();
    let mut rest = text;
    let mut left: Vec<&(&str, &str, &str)> = links.iter().collect();
    // the link whose word comes first in what is left of the text, until none is there
    while let Some((k, at)) = left.iter().enumerate().filter_map(|(k, l)| rest.find(l.0).map(|at| (k, at))).min_by_key(|&(_, at)| at) {
        let link = left.remove(k);
        job.append(&rest[..at], 0.0, plain.clone());
        let start = job.text.chars().count();
        job.append(link.0, 0.0, linked.clone());
        found.push((start..start + link.0.chars().count(), link));
        rest = &rest[at + link.0.len()..];
    }
    job.append(rest, 0.0, plain);
    let galley = ui.painter().layout_job(job);
    // a label, so the text can still be selected and read out; the links go over it
    let label = ui.add(egui::Label::new(galley.clone()));
    for (chars, link) in &found {
        let &(word, url, id) = *link;
        for (n, place) in drawn_at(&galley, chars.clone()).into_iter().enumerate() {
            let place = place.translate(label.rect.min.to_vec2());
            // one stop for the keys, the link's first line, when its word wraps
            let sense = if n == 0 { Sense::click() } else { Sense::CLICK };
            let r = ui.interact(place, label.id.with(id).with(n), sense).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(url);
            if n == 0 {
                r.widget_info(|| WidgetInfo::labeled(Role::Link, true, word));
                look::element(ui, id, word, &r, true);
                look::focus_ring(ui, &r, place, 2.0);
            }
            if r.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    }
}

/// Where `galley` drew its characters `chars` (counted from its start): one rectangle on each line
/// they are on, from the galley's corner. Each line holds one glyph for each of its characters,
/// in the text's order whichever way the line reads, and a paragraph's break counts as one.
pub(super) fn drawn_at(galley: &egui::Galley, chars: std::ops::Range<usize>) -> Vec<Rect> {
    let mut places = Vec::new();
    let mut first = 0;
    for row in &galley.rows {
        let mut place = Rect::NOTHING;
        for (i, glyph) in row.glyphs.iter().enumerate() {
            if chars.contains(&(first + i)) {
                place |= glyph.logical_rect();
            }
        }
        if place.is_positive() {
            places.push(place.translate(row.pos.to_vec2()));
        }
        first += row.glyphs.len() + usize::from(row.ends_with_newline);
    }
    places
}

/// Controls against the right edge, one row high. (A right-to-left layout straight in a column
/// takes the column's whole height: in a panel or dialog that grows it to fill the window.)
pub(super) fn right_aligned<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), add).inner).inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_wrap_at_spaces() {
        assert_eq!(wrap_lines("short\n\nalpha beta gamma", 11), ["short", "", "alpha beta", "gamma"]);
        assert_eq!(wrap_lines("abcdefghijkl", 5), ["abcde", "fghij", "kl"], "no space: cut at the width");
        assert_eq!(wrap_lines("ééé ééé", 4), ["ééé", "ééé"], "counts characters, not bytes");
    }

    #[test]
    fn the_built_in_notices_cover_the_licence_and_the_parts() {
        assert!(LICENCE_TEXT.contains("GNU AFFERO GENERAL PUBLIC LICENSE\n                       Version 3, 19 November 2007"));
        assert!(copyright().starts_with("Copyright ") && LICENCE_TEXT.starts_with(copyright()), "NOTICE's copyright line comes first");
        assert!(LICENCE_TEXT.contains("Third party notices for MP4 Split N Join"));
        assert!(LICENCE_TEXT.contains("SIL OPEN FONT LICENSE"));
    }
}
