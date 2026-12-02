//! The keys, the files dropped on the window, and the window's place remembered between runs.

use super::*;

impl App {
    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        if !matches!(self.dialog, Dialog::None) {
            return;
        }
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        if self.job.is_some() {
            if pressed(Modifiers::NONE, Key::Escape) {
                self.press(Command::ExportCancel);
            }
            return;
        }
        if self.jview.drag.is_some() && pressed(Modifiers::NONE, Key::Escape) {
            self.jview.drag = None; // put back where it was
        }
        if pressed(Modifiers::COMMAND, Key::O) {
            self.open_dialog();
        }
        if pressed(Modifiers::ALT, Key::X) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::Tab) {
            self.cycle_tab(false);
        }
        if pressed(Modifiers::COMMAND, Key::Tab) {
            self.cycle_tab(true);
        }
        if pressed(Modifiers::COMMAND, Key::W) {
            self.close_tab(self.active);
        }
        if ctx.text_edit_focused() {
            return;
        }
        if pressed(Modifiers::NONE, Key::J) {
            self.press(Command::Mode(if self.mode == Mode::Join { Mode::Split } else { Mode::Join }));
        }
        if pressed(Modifiers::NONE, Key::Space) {
            self.press(Command::PlayToggle);
        }
        // Alt+arrows first: a key asked for without modifiers matches it with Alt or Shift held too
        if self.mode == Mode::Join {
            for (k, later) in [(Key::ArrowLeft, false), (Key::ArrowRight, true)] {
                if pressed(Modifiers::ALT, k) {
                    self.move_selected(later);
                }
            }
        }
        // the same keys move the playhead in either mode (Shift before the plain arrows)
        for (m, k, cmd) in [(Modifiers::SHIFT, Key::ArrowLeft, Command::PlayStep { frames: 0, seconds: -1 }), (Modifiers::SHIFT, Key::ArrowRight, Command::PlayStep { frames: 0, seconds: 1 }), (Modifiers::NONE, Key::ArrowLeft, Command::PlayStep { frames: -1, seconds: 0 }), (Modifiers::NONE, Key::ArrowRight, Command::PlayStep { frames: 1, seconds: 0 }), (Modifiers::NONE, Key::ArrowUp, Command::PlayJump { forward: false }), (Modifiers::NONE, Key::ArrowDown, Command::PlayJump { forward: true })] {
            if pressed(m, k) {
                self.press(cmd);
            }
        }
        match self.mode {
            Mode::Split => {
                if pressed(Modifiers::NONE, Key::S) {
                    self.press(Command::SplitHere { video: None, at: None });
                }
                if pressed(Modifiers::NONE, Key::K) {
                    self.toggle_current();
                }
            }
            Mode::Join => {
                if pressed(Modifiers::NONE, Key::Delete) {
                    self.press(Command::JoinRemove { place: None });
                }
            }
        }
    }

    pub(super) fn dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if self.job.is_none() {
            for path in dropped {
                self.open(&path);
            }
        }
    }

    pub(super) fn remember_window(&mut self, ctx: &egui::Context) {
        let (outer, inner, maximized, minimized) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.maximized.unwrap_or(false), v.minimized.unwrap_or(false))
        });
        if minimized {
            return;
        }
        if maximized {
            if let Some(p) = &mut self.place {
                p.maximized = true;
            }
        } else if let (Some(o), Some(i)) = (outer, inner) {
            self.place = Some(WindowPlace { x: o.min.x, y: o.min.y, width: i.width(), height: i.height(), maximized: false });
        }
    }
}
