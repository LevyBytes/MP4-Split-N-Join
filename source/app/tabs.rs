//! Opening and closing videos, their tabs, and the switch between Split and Join modes.

use super::*;

impl App {
    pub(super) fn open_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().set_title(t!("open-title")).add_filter(t!("open-filter"), &["mp4", "m4v", "mov"]).add_filter(t!("open-all"), &["*"]);
        if let Some(dir) = &self.settings.last_dir {
            d = d.set_directory(dir);
        }
        if let Some(paths) = d.pick_files() {
            for path in paths {
                self.open(&path);
            }
        }
    }

    /// Open `path` from the window (file.open); a file that cannot be opened says why in a dialog.
    pub(super) fn open(&mut self, path: &Path) {
        if let Err(e) = self.run(Command::FileOpen { path: path.to_path_buf() }) {
            self.dialog = Dialog::Message { title: t!("open-failed"), text: e };
        }
    }

    /// Open `path` in a tab of its own and show it (or show its tab when it is open already); its
    /// number.
    pub(crate) fn open_video(&mut self, path: &Path) -> Result<usize, String> {
        let same = |a: &Path| std::fs::canonicalize(a).ok().zip(std::fs::canonicalize(path).ok()).is_some_and(|(x, y)| x == y) || a == path;
        if let Some(i) = self.videos.iter().position(|v| same(v.path())) {
            self.activate(i);
            return Ok(self.videos[i].number);
        }
        let v = Video::open(path, self.next_number, &self.ctx)?;
        self.next_number += 1;
        self.settings.last_dir = path.parent().map(Path::to_path_buf);
        self.settings.remember(path, v.duration().to_rational_round(1, 1000), v.bytes);
        let number = v.number;
        self.videos.push(v);
        self.activate(self.videos.len() - 1);
        Ok(number)
    }

    /// Show tab `i` in Split mode.
    pub(crate) fn activate(&mut self, i: usize) {
        if i >= self.videos.len() {
            return;
        }
        self.pause();
        self.active = i;
        self.mode = Mode::Split;
        self.show_tab = Some(i);
        let v = &mut self.videos[i];
        v.player.show(v.pos);
        self.time_text = v.fmt(v.pos);
        self.title();
    }

    pub(super) fn title(&self) {
        let title = match (self.mode, self.video()) {
            (Mode::Join, Some(_)) => t!("title-joined", product = TITLE),
            (Mode::Split, Some(v)) => format!("{} - {TITLE}", v.name()),
            (_, None) => TITLE.to_owned(),
        };
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
    }

    /// Close tab `i` from the window (file.close); asks first when parts of it are in the join.
    pub(crate) fn close_tab(&mut self, i: usize) {
        if self.job.is_some() || i >= self.videos.len() {
            return;
        }
        let number = self.videos[i].number;
        let joined = self.join.count_of(number);
        if joined > 0 {
            let answer = rfd::MessageDialog::new().set_title(t!("close-title")).set_description(t!("close-text", number = number, count = joined)).set_buttons(rfd::MessageButtons::YesNo).set_level(rfd::MessageLevel::Warning).show();
            if answer != rfd::MessageDialogResult::Yes {
                return;
            }
        }
        self.press(Command::FileClose { video: Some(number), remove_from_join: true });
    }

    /// Close tab `i`, taking its parts out of the join.
    pub(crate) fn close_video(&mut self, i: usize) {
        let number = self.videos[i].number;
        self.pause();
        self.join.remove_video(number);
        self.videos.remove(i);
        self.jpos = self.jpos.min(self.join.total());
        self.jview.shown = None;
        if self.videos.is_empty() {
            self.active = 0;
            self.mode = Mode::Split;
            self.title();
            return;
        }
        let next = if self.active > i { self.active - 1 } else { self.active.min(self.videos.len() - 1) };
        if self.mode == Mode::Join && !self.join.is_empty() {
            self.active = next;
            self.jseek(self.jpos);
        } else {
            self.activate(next);
        }
    }

    pub(super) fn cycle_tab(&mut self, forward: bool) {
        let n = self.videos.len();
        if n == 0 {
            return;
        }
        let i = if self.mode == Mode::Join {
            self.active
        } else if forward {
            (self.active + 1) % n
        } else {
            (self.active + n - 1) % n
        };
        self.press(Command::VideoSelect { video: self.videos[i].number });
    }

    /// Split mode, or Join mode.
    pub(crate) fn set_mode(&mut self, mode: Mode) {
        if self.mode == mode || self.videos.is_empty() {
            return;
        }
        self.pause();
        self.mode = mode;
        match mode {
            Mode::Split => self.activate(self.active),
            Mode::Join => {
                self.jseek(self.jpos);
                self.title();
            }
        }
    }
}
