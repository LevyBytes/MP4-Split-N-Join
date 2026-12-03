//! Export: the folder the files go to, and the job that writes them in the background.

use super::*;

impl App {
    /// The Save to folder: the chosen one, or the folder of `video` where files can go there (on
    /// Android, a folder picked whole, not the place of one picked video).
    pub(crate) fn output_folder(&self, video: Option<&Video>) -> Option<PathBuf> {
        self.settings.save_dir.clone().or_else(|| video.and_then(|v| v.path().parent()).filter(|d| crate::files::can_hold(d)).map(Path::to_path_buf))
    }

    /// Export from the window: the kept parts in Split mode (asking before replacing files), the
    /// joined video in Join mode.
    pub fn export(&mut self) {
        // on Android a part can't go beside its video (a picked document's folder can't be
        // written to): a folder is asked for first, and the export goes on once one is picked
        #[cfg(target_os = "android")]
        if self.settings.save_dir.is_none() && self.job.is_none() {
            self.android.export_after_folder = true;
            self.pick(Pick::SaveFolder, "", None);
            return;
        }
        match self.mode {
            Mode::Split => self.export_split(),
            Mode::Join => self.press(Command::ExportJoin { path: None, replace: false }),
        }
    }

    pub(super) fn export_split(&mut self) {
        self.pause();
        if self.job.is_some() {
            return;
        }
        let Some(folder) = self.output_folder(self.video()) else { return };
        let existing: Vec<PathBuf> = self.split_files(&folder).into_iter().filter(|p| crate::files::exists(p)).collect();
        if !existing.is_empty() {
            let names: Vec<String> = existing.iter().map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).collect();
            let n = names.len();
            let text = format!("{}\n{}\n\n{}", t!("replace-where", count = n, folder = crate::files::shown(&folder)), names.join("\n"), t!("replace-ask", count = n));
            self.confirm(t!("replace-title"), text, Then::ExportSplit);
            return;
        }
        self.press(Command::ExportSplit { video: None, folder: None, replace: true });
    }

    /// The files the kept parts of the video shown become in `folder`.
    pub(crate) fn split_files(&self, folder: &Path) -> Vec<PathBuf> {
        self.video().map(|v| v.planned(&v.rows(), folder).into_iter().flatten().collect()).unwrap_or_default()
    }

    /// Start writing the kept parts of the video shown to `folder`; the files it writes.
    pub(crate) fn start_split(&mut self, folder: PathBuf) -> Result<Vec<PathBuf>, String> {
        self.pause();
        let v = self.video().ok_or("no video is shown")?;
        let number = v.number;
        let input = v.path().to_path_buf();
        let rows = v.rows();
        let planned = v.planned(&rows, &folder);
        let mut parts = Vec::new();
        for (i, (row, path)) in rows.iter().zip(planned).enumerate() {
            if let Some(path) = path {
                parts.push(Part { start: row.start, end: (i + 1 < rows.len()).then_some(row.end), path });
            }
        }
        if parts.is_empty() {
            return Err("no part is kept".into());
        }
        let progress = Arc::new(Progress::default());
        let files: Vec<PathBuf> = parts.iter().map(|p| p.path.clone()).collect();
        let thread = {
            let progress = progress.clone();
            std::thread::Builder::new().name("split".into()).spawn(move || split(&input, &parts, &progress)).map_err(|e| e.to_string())?
        };
        self.status = None;
        self.job = Some(Job { kind: JobKind::Split, video: Some(number), progress, thread: Some(thread), began: Instant::now(), files: files.clone(), folder });
        Ok(files)
    }

    pub(crate) fn cancel(&self) {
        if let Some(job) = &self.job {
            job.progress.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub(crate) fn poll_job(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.job else { return };
        if !job.thread.as_ref().is_none_or(JoinHandle::is_finished) {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let result = job.thread.take().map_or_else(|| Err(SplitError::Failed("the writing thread did not start".into())), |t| t.join().unwrap_or_else(|_| Err(SplitError::Failed("the writing thread crashed".into()))));
        let secs = job.began.elapsed().as_secs_f64();
        let kind = job.kind;
        self.status = Some(match result {
            Ok(()) => Status::Done { kind, files: std::mem::take(&mut job.files), folder: job.folder.clone(), secs },
            Err(SplitError::Cancelled) => Status::Cancelled(kind),
            Err(SplitError::Failed(e)) => Status::Failed(kind, e),
        });
        self.job = None;
    }

    pub(crate) fn status_line(&self, status: &Status) -> String {
        match status {
            Status::Done { files, folder, secs, .. } => t!("export-done", count = files.len(), folder = crate::files::shown(folder), seconds = format!("{secs:.1}")),
            Status::Cancelled(_) => t!("export-cancelled"),
            Status::Failed(_, e) => t!("export-failed", error = e.as_str()),
        }
    }
}
