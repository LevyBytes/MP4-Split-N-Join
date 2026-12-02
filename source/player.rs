//! The preview: a decoding thread that shows the frame at a time (seeking) or runs ahead of the
//! playback clock (playing), converting pictures to RGBA at about the size they are shown.
//!
//! Decoding is FilmCraft's `Mp4Source`: OS hardware decoders where available, exact seeking to any
//! frame however far apart the keyframes are, and the frames of the current GOP cached, so stepping
//! back and forth is immediate. A joined video is read through [`crate::edits::wrap`].

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::timeline::Timeline;
use filmcraft_media::{FrameRequest, SharedSource};
use filmcraft_time::Tick;

/// An opened file.
pub struct Movie {
    pub path: PathBuf,
    pub source: SharedSource,
    pub timeline: Arc<Timeline>,
    pub width: u32,
    pub height: u32,
    /// Display aspect ratio (width / height, pixel aspect applied).
    pub aspect: f32,
    /// What its parts must share with other videos' to be joined without re-encoding.
    pub format: crate::join::Format,
}

impl Movie {
    pub fn open(path: &Path) -> Result<Movie, String> {
        let shown = path.display();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let reader = filmcraft_media::reader::FileReader::open(path).map_err(|e| format!("{shown}: {e}"))?;
        let source = filmcraft_codecs::Mp4Source::open_reader(&name, Arc::new(reader)).map_err(|e| format!("{shown}: {e}"))?;
        let file = std::fs::File::open(path).map_err(|e| format!("{shown}: {e}"))?;
        let index = filmcraft_isobmff::open(&file).map_err(|e| format!("{shown}: {e}"))?;
        // a joined video's parts each placed by their own edit list entry
        let source: SharedSource = crate::edits::wrap(Arc::new(source), &index);
        let info = source.info();
        let Some(video) = info.video.clone() else { return Err(crate::t!("error-no-video", file = shown.to_string())) };
        let timeline = Timeline::new(&index, info.duration);
        if timeline.frames.is_empty() {
            return Err(crate::t!("error-no-frames", file = shown.to_string()));
        }
        let (pn, pd) = (video.par.0.max(1) as f32, video.par.1.max(1) as f32);
        let aspect = (video.width.max(1) as f32 * pn / pd) / video.height.max(1) as f32;
        let format = crate::join::Format::of(&index, &timeline, video.width, video.height);
        Ok(Movie { path: path.to_path_buf(), source, timeline: Arc::new(timeline), width: video.width, height: video.height, aspect, format })
    }
}

/// A converted picture.
pub struct Picture {
    /// The command it answers; older ones are dropped.
    pub generation: u64,
    /// Start of the frame.
    pub time: Tick,
    pub image: egui::ColorImage,
}

enum Command {
    /// Show the frame that starts at `start`.
    Show { generation: u64, start: Tick },
    /// Decode frames from index `from` on, ahead of the clock.
    Play { generation: u64, from: usize },
    /// Stop playing; keep what is shown.
    Pause,
}

/// Pictures decoded ahead while playing.
const AHEAD: usize = 6;

struct Shared {
    pictures: Mutex<VecDeque<Picture>>,
    room: Condvar,
    /// Width in physical pixels the picture is shown at (0: unknown).
    shown_width: AtomicU32,
    /// The playback clock, as last published by the window.
    now: AtomicI64,
    /// The playback generation that has decoded its last frame.
    finished: AtomicU64,
    /// Last decoding error, for the status line.
    error: Mutex<Option<String>>,
}

pub struct Player {
    commands: Option<Sender<Command>>,
    shared: Arc<Shared>,
    generation: u64,
    thread: Option<JoinHandle<()>>,
}

impl Player {
    pub fn new(movie: &Movie, ctx: egui::Context) -> Player {
        let shared = Arc::new(Shared { pictures: Mutex::new(VecDeque::new()), room: Condvar::new(), shown_width: AtomicU32::new(0), now: AtomicI64::new(0), finished: AtomicU64::new(0), error: Mutex::new(None) });
        let (tx, rx) = mpsc::channel();
        let worker = Worker { source: movie.source.clone(), timeline: movie.timeline.clone(), shared: shared.clone(), ctx, commands: rx };
        let thread = std::thread::Builder::new().name("decode".into()).spawn(move || worker.run()).ok();
        Player { commands: Some(tx), shared, generation: 0, thread }
    }

    fn send(&mut self, make: impl FnOnce(u64) -> Command) {
        self.generation += 1;
        let c = make(self.generation);
        if let Some(tx) = &self.commands {
            let _ = tx.send(c);
        }
        self.shared.room.notify_all();
    }

    /// Show the frame that starts at `start`.
    pub fn show(&mut self, start: Tick) {
        self.send(|generation| Command::Show { generation, start });
    }

    /// Play from frame `from`.
    pub fn play(&mut self, from: usize, now: Tick) {
        self.set_now(now);
        self.send(|generation| Command::Play { generation, from });
    }

    pub fn pause(&mut self) {
        self.generation += 1;
        if let Some(tx) = &self.commands {
            let _ = tx.send(Command::Pause);
        }
        self.shared.room.notify_all();
    }

    pub fn set_now(&self, now: Tick) {
        self.shared.now.store(now.0, Ordering::Relaxed);
    }

    pub fn set_shown_width(&self, px: u32) {
        self.shared.shown_width.store(px, Ordering::Relaxed);
    }

    /// The newest picture due: playing, the last one whose frame has started by `now`; otherwise
    /// the answer to the last [`show`](Self::show).
    pub fn take(&self, now: Option<Tick>) -> Option<Picture> {
        let mut q = self.shared.pictures.lock().unwrap_or_else(PoisonError::into_inner);
        let mut newest = None;
        while let Some(p) = q.front() {
            if p.generation != self.generation {
                q.pop_front();
                continue;
            }
            if now.is_some_and(|n| p.time > n) {
                break;
            }
            newest = q.pop_front();
        }
        drop(q);
        self.shared.room.notify_all();
        newest
    }

    /// Playing has shown every frame up to the end.
    pub fn finished(&self) -> bool {
        self.shared.finished.load(Ordering::Relaxed) == self.generation && self.shared.pictures.lock().map_or(true, |q| q.iter().all(|p| p.generation != self.generation))
    }

    pub fn error(&self) -> Option<String> {
        self.shared.error.lock().ok().and_then(|e| e.clone())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.commands = None;
        self.shared.room.notify_all();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Worker {
    source: SharedSource,
    timeline: Arc<Timeline>,
    shared: Arc<Shared>,
    ctx: egui::Context,
    commands: Receiver<Command>,
}

impl Worker {
    fn run(self) {
        let mut pending = None;
        loop {
            let command = match pending.take() {
                Some(c) => c,
                None => match self.commands.recv() {
                    Ok(c) => c,
                    Err(_) => return,
                },
            };
            // only the newest command matters (a dragged slider sends many)
            let command = self.latest(command);
            match command {
                Command::Show { generation, start } => {
                    if let Some(p) = self.picture(generation, start) {
                        let mut q = self.shared.pictures.lock().unwrap_or_else(PoisonError::into_inner);
                        q.clear();
                        q.push_back(p);
                    }
                    self.ctx.request_repaint();
                }
                Command::Play { generation, from } => pending = self.play(generation, from),
                Command::Pause => {}
            }
        }
    }

    /// A command that interrupts playing; the window closing stops it too.
    fn interrupt(&self) -> Option<Command> {
        match self.commands.try_recv() {
            Ok(c) => Some(c),
            Err(TryRecvError::Disconnected) => Some(Command::Pause),
            Err(TryRecvError::Empty) => None,
        }
    }

    fn latest(&self, mut command: Command) -> Command {
        while let Ok(c) = self.commands.try_recv() {
            command = c;
        }
        command
    }

    /// Decode ahead of the clock until the end or the next command, which is returned.
    fn play(&self, generation: u64, from: usize) -> Option<Command> {
        let frames = &self.timeline.frames;
        let mut i = from;
        while i < frames.len() {
            // wait for room in the queue
            {
                let mut q = self.shared.pictures.lock().unwrap_or_else(PoisonError::into_inner);
                while q.iter().filter(|p| p.generation == generation).count() >= AHEAD {
                    if let Some(c) = self.interrupt() {
                        return Some(c);
                    }
                    q = self.shared.room.wait_timeout(q, Duration::from_millis(15)).map(|(q, _)| q).unwrap_or_else(|e| e.into_inner().0);
                }
            }
            if let Some(c) = self.interrupt() {
                return Some(c);
            }
            // behind the clock: go straight to the frame being shown now
            let now = Tick(self.shared.now.load(Ordering::Relaxed));
            if let Some(k) = self.timeline.frame_index(now)
                && k > i + 1
            {
                i = k;
            }
            if let Some(p) = self.picture(generation, frames[i]) {
                self.shared.pictures.lock().unwrap_or_else(PoisonError::into_inner).push_back(p);
                self.ctx.request_repaint();
            }
            i += 1;
        }
        self.shared.finished.store(generation, Ordering::Relaxed);
        self.ctx.request_repaint();
        None
    }

    fn picture(&self, generation: u64, start: Tick) -> Option<Picture> {
        let frame = match self.source.video_frame(FrameRequest::full(self.timeline.request_time(start))) {
            Ok(f) => f,
            Err(e) => {
                *self.shared.error.lock().unwrap_or_else(PoisonError::into_inner) = Some(e.to_string());
                return None;
            }
        };
        // decimate to no smaller than the picture is shown
        let shown = self.shared.shown_width.load(Ordering::Relaxed);
        let n = frame.width.checked_div(shown).map_or(1, |n| n.max(1) as usize);
        let image = match frame.to_opaque_srgb8(n) {
            Some(rgba) => {
                let (w, h) = frame.decimated_size(n);
                egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba)
            }
            None => egui::ColorImage::from_rgba_unmultiplied([frame.width as usize, frame.height as usize], &frame.to_rgba8()),
        };
        Some(Picture { generation, time: start, image })
    }
}
