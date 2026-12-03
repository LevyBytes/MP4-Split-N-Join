//! What agents ask the app, both ways in: the commands, what is open, a video's facts, its frames
//! and their pictures, and how an export is going; and, through a window started with
//! `--control`, the window itself: its controls by stable id, clicks, drags, keys, typing and
//! screenshots. `--mcp` and the terminal ask [`App::control`] of an app without a window; the
//! bridge asks the window's own app the same over the pipe (`pipe.rs`), between its frames.
//!
//! `control/reports.rs`: what agents read.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2};
use filmcraft_media::FrameRequest;
use filmcraft_time::Tick;
use serde_json::{Value, json};

use crate::app::{App, Dialog, JobKind, Mode, Status};
use crate::colours;
use crate::commands::{At, Command, SPECS, input_schema, mode_name, parse_at, rate_name, time_json};
use crate::look::Element;
use crate::pipe;
use crate::player::Movie;
use crate::timefmt;

mod reports;

/// Frames `frames_list` gives at most.
pub const MAX_FRAMES: usize = 600;
/// Widest picture `render_frame` makes, and its width unless asked.
pub const MAX_WIDTH: u32 = 1280;
pub const WIDTH: u32 = 640;

/// A request from the bridge, answered between frames.
pub struct Request {
    pub method: String,
    pub params: Value,
    pub reply: Sender<Result<Value, String>>,
}

/// What the app keeps for agents.
#[derive(Default)]
pub struct Agents {
    /// No window: `--mcp`, or the terminal.
    pub headless: bool,
    /// The window's controls as the last frame drew them.
    pub elements: Vec<Element>,
    /// Requests from the bridge.
    pub requests: Option<Receiver<Request>>,
    /// Input an agent asked for, fed to the window a step a frame.
    pub synthetic: VecDeque<Event>,
    /// Replies owed once that input has all been fed.
    pub waiting: Vec<(Sender<Result<Value, String>>, Value)>,
    /// The pipe this window listens on (`--control`).
    pub pipe: Option<String>,
}

fn kind_name(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Split => "split",
        JobKind::Join => "join",
    }
}

fn status_json(s: &Status) -> Value {
    match s {
        Status::Done { kind, files, folder, secs } => json!({"kind": kind_name(*kind), "result": "done", "files": files, "folder": folder, "seconds": (secs * 1000.0).round() / 1000.0}),
        Status::Cancelled(kind) => json!({"kind": kind_name(*kind), "result": "cancelled"}),
        Status::Failed(kind, e) => json!({"kind": kind_name(*kind), "result": "failed", "error": e}),
    }
}

/// The facts of an opened file.
fn facts(m: &Movie, bytes: u64, number: Option<usize>) -> Value {
    let tl = &m.timeline;
    let hours = timefmt::shows_hours(tl.duration);
    json!({
        "video": number,
        "name": m.path.file_name().map(|n| n.to_string_lossy().into_owned()),
        "path": m.path,
        "bytes": bytes,
        "format": m.format.describe(),
        "width": m.width,
        "height": m.height,
        "aspect": (f64::from(m.aspect) * 1000.0).round() / 1000.0,
        "fps": (m.format.fps * 1000.0).round() / 1000.0,
        "duration": time_json(tl.duration, hours, None),
        "frames": tl.frames.len(),
        "keyframes": tl.keyframes.len(),
    })
}

/// The frame that starts at `start`, `width` pixels wide (at most the recording's), as JPEG.
pub fn render(movie: &Movie, start: Tick, width: u32) -> Result<(Vec<u8>, u32, u32), String> {
    let frame = movie.source.video_frame(FrameRequest::full(movie.timeline.request_time(start))).map_err(|e| e.to_string())?;
    let width = width.clamp(16, MAX_WIDTH).min(frame.width.max(16));
    let n = (frame.width / width).max(1) as usize;
    let (rgba, w, h) = match frame.to_opaque_srgb8(n) {
        Some(rgba) => {
            let (w, h) = frame.decimated_size(n);
            (rgba, w, h)
        }
        None => (frame.to_rgba8(), frame.width as usize, frame.height as usize),
    };
    let img = image::RgbaImage::from_raw(w as u32, h as u32, rgba).ok_or("the decoded picture is not the size it says")?;
    let height = ((width as f32 / movie.aspect.max(0.01)).round() as u32).max(1);
    let img = image::imageops::resize(&img, width, height, image::imageops::FilterType::Triangle);
    Ok((jpeg(&img)?, width, height))
}

/// `img` as a JPEG of quality 85.
pub fn jpeg(img: &image::RgbaImage) -> Result<Vec<u8>, String> {
    let rgb: Vec<u8> = img.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode(&rgb, img.width(), img.height(), image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// `"Ctrl+Shift+Tab"` as egui's key and modifiers.
fn parse_key(text: &str) -> Result<(Key, Modifiers), String> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::COMMAND | Modifiers::CTRL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "alt" => modifiers |= Modifiers::ALT,
            name => {
                let named = match name {
                    "left" => "ArrowLeft",
                    "right" => "ArrowRight",
                    "up" => "ArrowUp",
                    "down" => "ArrowDown",
                    "esc" => "Escape",
                    "del" => "Delete",
                    "return" => "Enter",
                    _ => part,
                };
                key = Key::from_name(named).or_else(|| Key::from_name(&named.to_ascii_uppercase()));
                if key.is_none() {
                    return Err(format!("`{part}` is not a key: give names as \"Space\", \"S\", \"Left\", \"Ctrl+O\", \"Shift+Right\""));
                }
            }
        }
    }
    key.map(|k| (k, modifiers)).ok_or_else(|| format!("`{text}` names no key"))
}

impl App {
    /// The window answers the bridge: start listening on the pipe (Windows) or socket (Linux) for
    /// this account, or on `name`'s (`--pipe`). Nothing is written to say where; returns its path.
    pub fn listen(&mut self, name: Option<&str>) -> Result<String, String> {
        let name = pipe::pipe_name(name)?;
        let (tx, rx) = mpsc::channel::<Request>();
        let ctx = self.ctx.clone();
        pipe::listen(&name, move |method, params| {
            let (reply, answer) = mpsc::channel();
            tx.send(Request { method, params, reply }).ok()?;
            ctx.request_repaint();
            Some(match answer.recv_timeout(pipe::IDLE) {
                Ok(Ok(v)) => json!({"ok": true, "result": v}),
                Ok(Err(e)) => json!({"ok": false, "error": e}),
                Err(mpsc::RecvTimeoutError::Timeout) => json!({"ok": false, "error": "the window did not answer within two minutes"}),
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
            })
        })?;
        self.agents.requests = Some(rx);
        self.agents.pipe = Some(name.clone());
        Ok(name)
    }

    /// [`App::listen`] for a window started with `--control`; a failure says why in a dialog.
    pub fn start_control(&mut self, name: Option<&str>) {
        if let Err(e) = self.listen(name) {
            self.dialog = Dialog::Message { title: crate::t!("agents-failed"), text: e };
        }
    }

    /// Stop answering the bridge: its connections close, and on Linux its socket file is deleted
    /// (a Windows pipe goes when the program ends).
    pub fn stop_listening(&mut self) {
        if let Some(pipe) = self.agents.pipe.take() {
            pipe::forget(&pipe);
        }
        self.agents.requests = None;
    }

    /// Answer the bridge's requests (at the start of a frame).
    pub(crate) fn serve_agents(&mut self) {
        let requests: Vec<Request> = self.agents.requests.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for r in requests {
            match r.method.as_str() {
                "ui.click" | "ui.drag" | "ui.key" | "ui.type" => match self.queue_input(&r.method, &r.params) {
                    Ok(v) => self.agents.waiting.push((r.reply, v)),
                    Err(e) => {
                        let _ = r.reply.send(Err(e));
                    }
                },
                "ui.screenshot" => self.screenshot(&r.params, r.reply),
                _ => {
                    let _ = r.reply.send(self.control(&r.method, &r.params));
                }
            }
        }
    }

    /// At the end of a frame: the replies owed for input that has all been fed.
    pub(crate) fn settle_agents(&mut self) {
        if self.agents.synthetic.is_empty() {
            for (tx, v) in self.agents.waiting.drain(..) {
                let _ = tx.send(Ok(v));
            }
        } else {
            self.ctx.request_repaint();
        }
    }

    /// The next step of an agent's input: one pointer event, or keys and text up to a key's
    /// release (so egui sees a press, moves and a release as a drag, not one click).
    pub fn synthetic_step(&mut self) -> Vec<Event> {
        let q = &mut self.agents.synthetic;
        let pointer = |e: &Event| matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. });
        let n = match q.front() {
            None => 0,
            Some(e) if pointer(e) => 1,
            Some(_) => q.iter().position(|e| pointer(e) || matches!(e, Event::Key { pressed: false, .. })).map_or(q.len(), |i| if pointer(&q[i]) { i } else { i + 1 }),
        };
        q.drain(..n).collect()
    }

    /// Everything an agent may ask.
    pub fn control(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        let window_only = || Err::<Value, String>("this needs the window: start MP4 Split N Join with --control and use the bridge (--mcp --bridge)".into());
        match method {
            "commands" => Ok(self.commands_json()),
            "describe" => {
                let id = params.get("id").and_then(Value::as_str).unwrap_or_default();
                let s = SPECS.iter().find(|s| s.id == id).ok_or_else(|| format!("unknown command `{id}`"))?;
                Ok(json!({"id": s.id, "title": s.title, "keys": s.keys, "help": s.help, "arguments": input_schema(s), "writes_files": s.writes}))
            }
            "run" => {
                let id = params.get("id").and_then(Value::as_str).ok_or("missing `id`: the command to run, as command_list names it")?;
                let args = params.get("args").cloned().filter(|a| !a.is_null()).unwrap_or_else(|| json!({}));
                let cmd = Command::parse(id, &args)?;
                self.run(cmd).map_err(|e| format!("{id}: {e}"))
            }
            "doc" => Ok(self.doc_json()),
            "video" => self.video_json(params),
            "frames" => self.frames_json(params),
            "frame" => self.frame_picture(params),
            "job" => Ok(self.job_json()),
            "ui.inspect" | "ui.elements" | "ui.click" | "ui.drag" | "ui.key" | "ui.type" | "ui.screenshot" if self.agents.headless => window_only(),
            "ui.inspect" => Ok(self.ui_json()),
            "ui.elements" => {
                let prefix = params.get("prefix").and_then(Value::as_str).unwrap_or("");
                let list: Vec<Value> = self.agents.elements.iter().filter(|e| e.id.starts_with(prefix)).map(|e| json!({"id": e.id, "label": e.label, "rect": [e.rect.left(), e.rect.top(), e.rect.width(), e.rect.height()], "enabled": e.enabled})).collect();
                Ok(json!({"elements": list}))
            }
            "ui.click" | "ui.drag" | "ui.key" | "ui.type" | "ui.screenshot" => Err("answered between the window's frames".into()),
            _ => Err(format!("unknown request `{}`", method.chars().take(64).collect::<String>())),
        }
    }

    /// Where element `id` is now, or why it cannot be used.
    fn element_at(&self, id: &str) -> Result<Pos2, String> {
        let e = self.agents.elements.iter().find(|e| e.id == id).ok_or_else(|| format!("no control `{id}` on screen now (ui_elements lists them)"))?;
        if !e.enabled {
            return Err(format!("`{id}` ({}) is disabled now", e.label));
        }
        Ok(e.rect.center())
    }

    /// A point given as an element id or `[x, y]`.
    fn point(&self, v: Option<&Value>, name: &str) -> Result<Pos2, String> {
        match v {
            Some(Value::String(id)) => self.element_at(id),
            Some(Value::Array(xy)) if xy.len() == 2 && xy.iter().all(Value::is_number) => Ok(pos2(xy[0].as_f64().unwrap_or(0.0) as f32, xy[1].as_f64().unwrap_or(0.0) as f32)),
            _ => Err(format!("`{name}` must be a control's id or [x, y]")),
        }
    }

    fn queue_input(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        let q = &mut Vec::new();
        let reply = match method {
            "ui.click" => {
                let pos = match (params.get("id"), params.get("x"), params.get("y")) {
                    (Some(Value::String(id)), _, _) => self.element_at(id)?,
                    (None, Some(x), Some(y)) if x.is_number() && y.is_number() => pos2(x.as_f64().unwrap_or(0.0) as f32, y.as_f64().unwrap_or(0.0) as f32),
                    _ => return Err("give the control's `id`, or `x` and `y`".into()),
                };
                let button = if params.get("button").and_then(Value::as_str) == Some("right") { PointerButton::Secondary } else { PointerButton::Primary };
                let count = params.get("count").and_then(Value::as_u64).unwrap_or(1).clamp(1, 2);
                q.push(Event::PointerMoved(pos));
                for _ in 0..count {
                    q.push(Event::PointerButton { pos, button, pressed: true, modifiers: Modifiers::NONE });
                    q.push(Event::PointerButton { pos, button, pressed: false, modifiers: Modifiers::NONE });
                }
                json!({"clicked": params.get("id").cloned().unwrap_or_else(|| json!([pos.x, pos.y])), "at": [pos.x, pos.y]})
            }
            "ui.drag" => {
                let (a, b) = (self.point(params.get("from"), "from")?, self.point(params.get("to"), "to")?);
                q.push(Event::PointerMoved(a));
                q.push(Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
                for i in 1..=8 {
                    q.push(Event::PointerMoved(a + (b - a) * (i as f32 / 8.0)));
                }
                q.push(Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
                json!({"dragged": [[a.x, a.y], [b.x, b.y]]})
            }
            "ui.key" => {
                let text = params.get("key").and_then(Value::as_str).ok_or("missing `key`")?;
                let (key, modifiers) = parse_key(text)?;
                q.push(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
                q.push(Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers });
                json!({"pressed": text})
            }
            _ => {
                let text = params.get("text").and_then(Value::as_str).ok_or("missing `text`")?;
                q.push(Event::Text(text.to_owned()));
                json!({"typed": text})
            }
        };
        self.agents.synthetic.extend(q.drain(..));
        self.ctx.request_repaint();
        Ok(reply)
    }

    /// The window, or one control of it, as JPEG at most `max_side` pixels on its longer side; sent
    /// once the next frame is drawn.
    fn screenshot(&mut self, params: &Value, reply: Sender<Result<Value, String>>) {
        let max_side = params.get("max_side").and_then(Value::as_u64).unwrap_or(1280).clamp(64, 2560) as u32;
        let crop = match params.get("id").and_then(Value::as_str) {
            Some(id) => match self.agents.elements.iter().find(|e| e.id == id) {
                Some(e) => Some(e.rect),
                None => {
                    let _ = reply.send(Err(format!("no control `{id}` on screen now (ui_elements lists them)")));
                    return;
                }
            },
            None => None,
        };
        let ppp = self.ctx.pixels_per_point();
        self.ctx.request_screenshot(move |image| {
            let _ = reply.send(shot(&image, crop, ppp, max_side));
        });
        self.ctx.request_repaint();
    }
}

/// A screenshot cropped to `crop` (points) and made no larger than `max_side`.
fn shot(image: &egui::ColorImage, crop: Option<Rect>, ppp: f32, max_side: u32) -> Result<Value, String> {
    let [w, h] = image.size;
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    let mut img = image::RgbaImage::from_raw(w as u32, h as u32, rgba).ok_or("the screenshot is not the size it says")?;
    if let Some(r) = crop {
        let x = (r.left() * ppp).max(0.0) as u32;
        let y = (r.top() * ppp).max(0.0) as u32;
        let cw = ((r.width() * ppp) as u32).min((w as u32).saturating_sub(x)).max(1);
        let ch = ((r.height() * ppp) as u32).min((h as u32).saturating_sub(y)).max(1);
        img = image::imageops::crop_imm(&img, x, y, cw, ch).to_image();
    }
    let (iw, ih) = img.dimensions();
    let scale = (max_side as f32 / iw.max(ih) as f32).min(1.0);
    if scale < 1.0 {
        img = image::imageops::resize(&img, ((iw as f32 * scale) as u32).max(1), ((ih as f32 * scale) as u32).max(1), image::imageops::FilterType::Triangle);
    }
    let data = jpeg(&img)?;
    Ok(json!({"mime": "image/jpeg", "data": craft_mcp_server::base64(&data), "width": img.width(), "height": img.height(), "text": format!("The window{}, {} × {} pixels", if crop.is_some() { ", one control of it" } else { "" }, img.width(), img.height())}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_named_as_the_keys_dialog_writes_them() {
        assert_eq!(parse_key("Space"), Ok((Key::Space, Modifiers::NONE)));
        assert_eq!(parse_key("S"), Ok((Key::S, Modifiers::NONE)));
        assert_eq!(parse_key("Shift+Left"), Ok((Key::ArrowLeft, Modifiers::SHIFT)));
        assert_eq!(parse_key("Ctrl+O").map(|(k, m)| (k, m.command)), Ok((Key::O, true)));
        assert!(parse_key("Hyper+Q").is_err());
    }
}
