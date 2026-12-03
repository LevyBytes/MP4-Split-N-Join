//! Questions with Yes and No, and the system's file pickers. On Windows and Linux they are the
//! system's own dialogs (rfd), answered at once; on Android a question is the window's own dialog
//! and a picker is Android's, both answered a frame or more later ([`App::picked`] takes the
//! answer then).

use super::*;

/// What Yes to a question goes on to do.
pub(crate) enum Then {
    /// Close the video with this number, taking its parts out of the join.
    Close(usize),
    /// Export the kept parts, replacing the files already there.
    ExportSplit,
    /// Open this session file in place of the open videos.
    Import(PathBuf),
}

/// What a file picker is asked for (the number MainActivity's picker takes on Android).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    Videos = 1,
    SaveFolder = 2,
    SessionOpen = 3,
    SessionSave = 4,
}

impl App {
    /// Ask `text` under `title`, and do `then` on Yes.
    pub(super) fn confirm(&mut self, title: String, text: String, then: Then) {
        #[cfg(not(target_os = "android"))]
        {
            let answer = rfd::MessageDialog::new().set_title(title).set_description(text).set_buttons(rfd::MessageButtons::YesNo).set_level(rfd::MessageLevel::Warning).show();
            if answer == rfd::MessageDialogResult::Yes {
                self.go_on(then);
            }
        }
        #[cfg(target_os = "android")]
        {
            self.dialog = Dialog::Confirm { title, text, then };
        }
    }

    pub(super) fn go_on(&mut self, then: Then) {
        match then {
            Then::Close(number) => self.press(Command::FileClose { video: Some(number), remove_from_join: true }),
            Then::ExportSplit => self.press(Command::ExportSplit { video: None, folder: None, replace: true }),
            Then::Import(path) => self.import_chosen(&path),
        }
    }

    /// Ask the system for `what`: files to open, a folder to save to, a session file to open, or
    /// where to save one (offered as `name`); the system's dialog starts in `start` where it can.
    pub(super) fn pick(&mut self, what: Pick, name: &str, start: Option<PathBuf>) {
        #[cfg(not(target_os = "android"))]
        {
            let chosen = match what {
                Pick::Videos => {
                    let mut d = rfd::FileDialog::new().set_title(t!("open-title")).add_filter(t!("open-filter"), &["mp4", "m4v", "mov"]).add_filter(t!("open-all"), &["*"]);
                    if let Some(dir) = &start {
                        d = d.set_directory(dir);
                    }
                    d.pick_files().unwrap_or_default()
                }
                Pick::SaveFolder => {
                    let mut d = rfd::FileDialog::new().set_title(t!("save-to"));
                    if let Some(f) = &start {
                        d = d.set_directory(f);
                    }
                    d.pick_folder().into_iter().collect()
                }
                Pick::SessionOpen => {
                    let mut d = rfd::FileDialog::new().set_title(t!("session-import-title")).add_filter(t!("session-filter"), &["json"]).add_filter(t!("open-all"), &["*"]);
                    if let Some(dir) = &start {
                        d = d.set_directory(dir);
                    }
                    d.pick_file().into_iter().collect()
                }
                Pick::SessionSave => {
                    let mut d = rfd::FileDialog::new().set_title(t!("session-export-title")).add_filter(t!("session-filter"), &["json"]).set_file_name(name);
                    if let Some(dir) = &start {
                        d = d.set_directory(dir);
                    }
                    d.save_file().into_iter().collect()
                }
            };
            self.picked(what, chosen);
        }
        #[cfg(target_os = "android")]
        {
            let _ = start;
            match crate::android::pick(what as i32, name) {
                Ok(()) => self.android.picking = Some(what),
                Err(e) => crate::android::log(&format!("the picker did not open: {e}")),
            }
        }
    }

    /// What the picker gave for `what` (nothing when it was cancelled).
    pub(super) fn picked(&mut self, what: Pick, paths: Vec<PathBuf>) {
        match what {
            Pick::Videos => {
                for path in paths {
                    self.open(&path);
                }
            }
            Pick::SaveFolder => {
                // an export waiting for the folder goes on once one is picked, and is dropped when
                // the picker is cancelled
                #[cfg(target_os = "android")]
                let export = std::mem::take(&mut self.android.export_after_folder);
                if let Some(dir) = paths.into_iter().next() {
                    self.settings.save_dir = Some(dir);
                    #[cfg(target_os = "android")]
                    if export {
                        self.export();
                    }
                }
            }
            Pick::SessionOpen => {
                let Some(path) = paths.into_iter().next() else { return };
                if self.videos.is_empty() {
                    self.import_chosen(&path);
                } else {
                    self.confirm(t!("session-import-title"), t!("session-replace"), Then::Import(path));
                }
            }
            Pick::SessionSave => {
                if let Some(path) = paths.into_iter().next()
                    && let Err(e) = self.run(Command::SessionExport { path, replace: true })
                {
                    self.dialog = Dialog::Message { title: t!("session-export-failed"), text: e };
                }
            }
        }
    }
}

/// On Android: what the picker was asked for, and an export waiting for a folder to save to.
#[cfg(target_os = "android")]
#[derive(Default)]
pub(crate) struct AndroidState {
    pub picking: Option<Pick>,
    pub export_after_folder: bool,
    pub picks: crate::android::Picks,
}

#[cfg(target_os = "android")]
impl App {
    /// Each frame on Android: the screen fitted, screen readers joined, and what the picker or a
    /// files app gave taken.
    pub(super) fn android_frame(&mut self, ctx: &egui::Context) {
        crate::android::fit_screen(ctx);
        crate::android::keep_window(ctx);
        crate::android::screen_readers(ctx);
        if let Some((what, paths)) = self.android.picks.take() {
            let kind = [Pick::Videos, Pick::SaveFolder, Pick::SessionOpen, Pick::SessionSave].into_iter().find(|p| *p as i32 == what);
            if kind == self.android.picking || kind == Some(Pick::Videos) {
                self.android.picking = None;
            }
            if let Some(kind) = kind {
                self.picked(kind, paths);
            }
        }
        if self.android.picking.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}
