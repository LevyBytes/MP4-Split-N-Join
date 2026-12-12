//! The window, as measured in the design mockups: the toolbar with Open, a tab for each open video
//! and the one Export button; the picture, the transport and the timeline; and on the right Split
//! Parts, or Join Parts once its bar is clicked (Join mode).
//!
//! - `split_view.rs`: Split mode's transport, timeline and parts.
//! - `join_view.rs`: Join mode's transport, timeline, parts and playback across seams.
//! - `app/`: the rest of the window, a file for each subject: `tabs.rs`, `playback.rs`,
//!   `export.rs`, `input.rs`, `toolbar.rs`, `columns.rs`, `dialogs.rs`, `spans.rs` and `text.rs`;
//!   `ask.rs` asks questions and opens the file pickers.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use egui::epaint::CornerRadius;
use egui::{Align, Align2, Color32, Frame, Id, Key, Layout, Margin, Modifiers, Rect, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, WidgetInfo, pos2, vec2};
use filmcraft_time::Tick;

use crate::audio::Sound;
use crate::colours;
use crate::commands::Command;
use crate::join::Join;
use crate::look::{self, Button, Icon, Kind, Palette};
use crate::settings::{Settings, ThemeChoice, WindowPlace};
use crate::split::{Part, Progress, SplitError, split};
pub use crate::video::Row;
use crate::video::Video;
use crate::{language, t, timefmt};

mod ask;
mod columns;
mod dialogs;
mod export;
mod input;
mod playback;
mod sessions;
mod spans;
mod tabs;
mod text;
mod toolbar;

use ask::{Pick, Then};
pub(crate) use columns::{diamond, pane_head};
pub(crate) use spans::{detail_start, pinching, span_length, span_narrower, span_text, span_wider, wheel_notches, wheel_notches_at};
pub(crate) use text::{clock, grouped, size_text};

pub(crate) const TITLE: &str = "MP4 Split N Join";
/// About's link in the owner's account of the project (`about-story` in the language packs).
pub(crate) const MP4TOOLS: &str = "https://sourceforge.net/projects/mp4joiner/";
pub(crate) const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// The owner's support links, the same as `.github/FUNDING.yml`.
pub(crate) const PATREON: &str = "https://www.patreon.com/LevyBytes";
pub(crate) const COFFEE: &str = "https://buymeacoffee.com/LevyBytes";
/// Where the parts About names come from: FilmCraft and craft-libs (the same repositories
/// `Cargo.toml` builds from), and Microsoft's Media Foundation, the hardware decoding on Windows.
pub(crate) const FILMCRAFT: &str = "https://github.com/storytold/filmcraft";
pub(crate) const CRAFT_LIBS: &str = "https://github.com/storytold/craft-libs";
pub(crate) const MEDIA_FOUNDATION: &str = "https://learn.microsoft.com/windows/win32/medfound/microsoft-media-foundation-sdk";
/// The lengths the detail strip under the timeline steps through, a notch of the mouse wheel at a
/// time, in seconds. Past the last one shorter than the recording comes the whole recording.
pub(crate) const SPANS: [i64; 16] = [1, 2, 5, 10, 20, 30, 60, 120, 300, 600, 1200, 1800, 3600, 7200, 18_000, 36_000];
/// The detail strip's first length: ten seconds.
pub(crate) const FIRST_SPAN: usize = 3;
/// The step past [`SPANS`]: the whole recording, however long it is.
pub(crate) const WHOLE: usize = SPANS.len();
/// egui scrolls this many points for a notch of the mouse wheel; a trackpad's points count so too.
pub(crate) const NOTCH: f32 = 40.0;

/// How the video is decoded: by the system's hardware decoder (named), or in software (and why).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decoding {
    Hardware(String),
    Software(String),
}

impl Decoding {
    /// As About says it, in the window's language: `hardware (Media Foundation), software when it
    /// can't`.
    pub(crate) fn text(&self) -> String {
        match self {
            Decoding::Hardware(name) => t!("decoding-hardware", name = name.as_str()),
            Decoding::Software(reason) => t!("decoding-software", reason = reason.as_str()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Split,
    Join,
}

pub(crate) struct Playing {
    pub sound: Option<Sound>,
    /// Where playback started, and when (the clock when there is no sound).
    pub from: Tick,
    pub began: Instant,
}

/// Playing the join: the piece playing, from where in its video and since when.
pub(crate) struct JoinPlaying {
    /// How many times faster than recorded the piece plays (a retimed part).
    pub(crate) speed: f64,
    pub piece: usize,
    pub sound: Option<Sound>,
    pub from: Tick,
    pub began: Instant,
    /// The next piece's first frame has been asked for (a different video's decoder).
    pub prepared: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JobKind {
    Split,
    Join,
}

pub(crate) struct Job {
    pub kind: JobKind,
    /// The video a Split export writes parts of.
    pub video: Option<usize>,
    pub progress: Arc<Progress>,
    pub thread: Option<JoinHandle<Result<(), SplitError>>>,
    pub began: Instant,
    pub files: Vec<PathBuf>,
    pub folder: PathBuf,
}

/// What the last export did, shown at the top of its pane until the next one.
pub(crate) enum Status {
    Done { kind: JobKind, files: Vec<PathBuf>, folder: PathBuf, secs: f64 },
    Cancelled(JobKind),
    Failed(JobKind, String),
}

impl Status {
    pub fn kind(&self) -> JobKind {
        match self {
            Status::Done { kind, .. } | Status::Cancelled(kind) | Status::Failed(kind, _) => *kind,
        }
    }
}

pub(crate) enum Dialog {
    None,
    Keys,
    About,
    Licences,
    /// ⋯ ▸ Language…: the system's language or a pack built in.
    Language,
    /// ⋯ ▸ Check for updates: GitHub's answer once it comes.
    Updates(crate::updates::Check),
    Message {
        title: String,
        text: String,
    },
    /// On Android, a question with Yes and No (on Windows and Linux the system's dialog asks it).
    #[cfg(target_os = "android")]
    Confirm {
        title: String,
        text: String,
        then: Then,
    },
}

/// A change to the split points or Keep and Skip of the video shown (split.remove, split.keep and
/// split.skip make them).
pub(crate) enum Action {
    Toggle(Tick),
    /// Remove the split point at the end of part `usize`.
    Join(usize),
    RemoveAll,
}

/// A piece being dragged along the join timeline: which one, and where on it the pointer took it.
pub(crate) struct Drag {
    pub from: usize,
    pub grab: f32,
}

/// Join mode's view: its timeline's zoom and scroll, what is being dragged, and its picture.
pub(crate) struct JoinView {
    /// 1 shows the whole join; more makes the timeline wider than the view.
    pub zoom: f32,
    /// How far the timeline is scrolled, in points.
    pub scroll: f32,
    pub drag: Option<Drag>,
    /// A row of the list being dragged.
    pub row_drag: Option<usize>,
    pub detail_anchor: Option<Tick>,
    /// How much the detail strip shows: a step of [`SPANS`], or [`WHOLE`].
    pub span: usize,
    pub texture: Option<TextureHandle>,
    /// The video number and time of the picture shown.
    pub shown: Option<(usize, Tick)>,
    /// The video whose player was last asked for a picture.
    pub asked: Option<usize>,
    /// Scroll Join Parts to its top (the caution tape asked for the frame rate choice).
    pub to_top: bool,
    /// Scroll the join list to its last row (a part was just added).
    pub to_end: bool,
}

pub struct App {
    pub(crate) ctx: egui::Context,
    pub(crate) settings: Settings,
    /// How video is decoded (About, and the tabs' tips).
    pub(crate) decoding: Decoding,
    /// The open videos, in tab order.
    pub(crate) videos: Vec<Video>,
    /// The tab shown in Split mode.
    pub(crate) active: usize,
    /// The number the next opened video gets.
    pub(crate) next_number: usize,
    pub(crate) mode: Mode,
    pub(crate) join: Join,
    /// The joined video's playhead (start of the frame shown).
    pub(crate) jpos: Tick,
    pub(crate) jview: JoinView,
    pub(crate) playing: Option<Playing>,
    pub(crate) jplaying: Option<JoinPlaying>,
    pub(crate) time_text: String,
    /// Where the detail strip's window began when a drag on it started.
    pub(crate) detail_anchor: Option<Tick>,
    pub(crate) job: Option<Job>,
    pub(crate) status: Option<Status>,
    pub(crate) dialog: Dialog,
    pub(crate) place: Option<WindowPlace>,
    /// How far the tabs are scrolled, and a tab to bring into view.
    pub(crate) tab_scroll: f32,
    pub(crate) show_tab: Option<usize>,
    /// Windows' "Show animations" (the Join Parts slide, the caution tape's stripes).
    pub(crate) animations: bool,
    /// The caution tape's words when its x hid it; it shows again when they change.
    pub(crate) tape_hidden: Option<String>,
    /// What agents use: the bridge, the window's controls by id, their input.
    pub(crate) agents: crate::control::Agents,
    /// The session as last saved, less its playheads, and when it last changed since.
    pub(crate) session_saved: Option<crate::session::Session>,
    pub(crate) session_changed: Option<Instant>,
    /// On Android: what the document picker was asked, and an export waiting for a folder.
    #[cfg(target_os = "android")]
    pub(crate) android: ask::AndroidState,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings, decoding: Decoding, file: Option<PathBuf>) -> App {
        look::install(&cc.egui_ctx);
        cc.egui_ctx.set_theme(settings.theme.preference());
        language::choose(settings.language.as_deref());
        let mut app = App::make(cc.egui_ctx.clone(), settings, decoding);
        // the session Remember settings kept, then a recording the program was started with
        app.reopen_session();
        if let Some(f) = file {
            app.open_file(&f);
        }
        app
    }

    /// The app without a window, for agents (`--mcp`) and the terminal: the same videos, parts,
    /// join and exports, run by the same commands, in English. It never writes the settings file.
    pub fn headless(settings: Settings, decoding: Decoding) -> App {
        language::choose(Some("en"));
        App::without_window(settings, decoding)
    }

    /// An app without a window that leaves the language as it is, for agents beside a window in the
    /// same program (Android's): it writes no settings.
    pub fn without_window(mut settings: Settings, decoding: Decoding) -> App {
        settings.no_save = true;
        let mut app = App::make(egui::Context::default(), settings, decoding);
        app.agents.headless = true;
        app.animations = false;
        app
    }

    fn make(ctx: egui::Context, settings: Settings, decoding: Decoding) -> App {
        App {
            ctx,
            place: settings.window,
            settings,
            decoding,
            videos: Vec::new(),
            active: 0,
            next_number: 1,
            mode: Mode::Split,
            join: Join::default(),
            jpos: Tick::ZERO,
            jview: JoinView { zoom: 1.0, scroll: 0.0, drag: None, row_drag: None, detail_anchor: None, span: FIRST_SPAN, texture: None, shown: None, asked: None, to_top: false, to_end: false },
            playing: None,
            jplaying: None,
            time_text: timefmt::format(Tick::ZERO, false),
            detail_anchor: None,
            job: None,
            status: None,
            dialog: Dialog::None,
            tab_scroll: 0.0,
            show_tab: None,
            animations: animations_on(),
            tape_hidden: None,
            agents: crate::control::Agents::default(),
            session_saved: None,
            session_changed: None,
            #[cfg(target_os = "android")]
            android: ask::AndroidState::default(),
        }
    }

    pub(crate) fn video(&self) -> Option<&Video> {
        self.videos.get(self.active)
    }

    pub(crate) fn video_mut(&mut self) -> Option<&mut Video> {
        self.videos.get_mut(self.active)
    }

    /// The open video numbered `number`, by its place in the tabs.
    pub(crate) fn index_of(&self, number: usize) -> Option<usize> {
        self.videos.iter().position(|v| v.number == number)
    }

    // ---- for tests and screenshots ------------------------------------------------------------

    /// The parts of the video shown, as the list shows them (empty until the first split point).
    pub fn parts(&self) -> Vec<Row> {
        self.video().map(Video::rows).unwrap_or_default()
    }
    pub fn position(&self) -> Tick {
        self.video().map_or(Tick::ZERO, |v| v.pos)
    }
    pub fn has_picture(&self) -> bool {
        match self.mode {
            Mode::Split => self.video().is_some_and(|v| v.texture.is_some()),
            Mode::Join => self.jview.texture.is_some(),
        }
    }
    pub fn go_to_seconds(&mut self, seconds: f64) {
        match self.mode {
            Mode::Split => self.seek(Tick::from_seconds_f64(seconds)),
            Mode::Join => self.jseek(Tick::from_seconds_f64(seconds)),
        }
    }
    pub fn set_save_dir(&mut self, dir: &Path) {
        self.settings.save_dir = Some(dir.to_path_buf());
    }
    pub fn exporting(&self) -> bool {
        self.job.is_some()
    }
    /// The text of the status message, if one shows.
    pub fn status_text(&self) -> Option<String> {
        self.status.as_ref().map(|s| self.status_line(s))
    }
    /// Open a video in a tab of its own (or show its tab when it is open already).
    pub fn open_file(&mut self, path: &Path) {
        self.open(path);
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    /// Remember settings (in ⋯): whether the settings are kept between runs.
    pub fn remembers_settings(&self) -> bool {
        self.settings.remember
    }
    /// Check for updates' dialog with `answer` as GitHub's (the window tests ask no one).
    pub fn show_updates(&mut self, answer: crate::updates::Answer) {
        self.dialog = Dialog::Updates(crate::updates::Check::answered(answer));
    }
    /// Language (in ⋯): the pack chosen, or `None` for the system's language.
    pub fn language_choice(&self) -> Option<&str> {
        self.settings.language.as_deref()
    }
    /// The open videos' numbers, in tab order, and the one shown.
    pub fn tabs(&self) -> (Vec<usize>, Option<usize>) {
        (self.videos.iter().map(|v| v.number).collect(), self.video().map(|v| v.number))
    }
    /// The join as `(video, part)` labels, in order.
    pub fn joined(&self) -> Vec<(usize, usize)> {
        self.join.pieces.iter().map(|p| (p.video, p.part)).collect()
    }
    /// The joined video's playhead.
    pub fn join_position(&self) -> Tick {
        self.jpos
    }

    /// How long the joined video plays (parts at another rate retimed).
    pub fn join_length(&self) -> Tick {
        self.join.total()
    }
}

/// Windows' "Show animations in Windows" (Settings, Accessibility, Visual effects).
fn animations_on() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, value: *mut core::ffi::c_void, ini: u32) -> i32;
        }
        const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
        let mut on: i32 = 1;
        // SAFETY: the call writes one BOOL into `on`, which lives for the call.
        let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
        ok == 0 || on != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        #[cfg(target_os = "android")]
        self.android_frame(&ctx);
        // the controls as the last frame drew them, then what agents ask of them
        self.agents.elements = look::take_elements(&ctx);
        self.serve_agents();
        self.remember_window(&ctx);
        self.dropped_files(&ctx);
        self.poll_job(&ctx);
        self.keys(&ctx);
        self.advance(&ctx);
        self.follow_join_rate();
        let p = *look::palette(ui);
        egui::Panel::top("toolbar").exact_size(52.0).resizable(false).frame(Frame::new().fill(p.chrome).inner_margin(Margin::symmetric(12, 0))).show(ui, |ui| self.toolbar(ui, &p));
        if let Some((text, name)) = self.notice() {
            egui::Panel::top("notice").exact_size(crate::tape::HEIGHT).resizable(false).frame(Frame::new()).show(ui, |ui| {
                let tape = crate::tape::show(ui, &text, &name, self.animations);
                if tape.closed {
                    self.tape_hidden = Some(text);
                } else if tape.clicked {
                    self.tape_clicked();
                }
            });
        }
        egui::Panel::right("pane").resizable(true).default_size(340.0).min_size(280.0).max_size(520.0).frame(Frame::new().fill(p.surface)).show(ui, |ui| self.pane(ui, &p));
        egui::CentralPanel::default().frame(Frame::new().fill(if self.videos.is_empty() { p.surface } else { p.video })).show(ui, |ui| self.main_column(ui, &p));
        self.dialogs(&ctx, &p);
        self.settle_agents();
        self.keep_session(&ctx);
    }

    /// An agent's clicks, drags, keys and text, a step a frame, in a window that need not have the
    /// keyboard.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let step = self.synthetic_step();
        if !step.is_empty() {
            raw.focused = true;
            raw.events.extend(step);
        }
    }

    fn on_exit(&mut self) {
        self.stop_listening();
        self.pause();
        self.cancel();
        if let Some(t) = self.job.as_mut().and_then(|j| j.thread.take()) {
            let _ = t.join();
        }
        self.save_settings();
    }
}
