//! What agents read: the commands, the document, the job, a video's facts, frames and pictures,
//! and the window's elements.

use super::*;

impl App {
    pub(super) fn commands_json(&self) -> Value {
        let list: Vec<Value> = SPECS
            .iter()
            .map(|s| {
                let why = self.why_not(s.id);
                json!({"id": s.id, "title": s.title, "keys": s.keys, "help": s.help, "arguments": input_schema(s), "writes_files": s.writes, "enabled": why.is_none(), "why_not": why})
            })
            .collect();
        json!({"commands": list})
    }

    pub(super) fn doc_json(&mut self) -> Value {
        let export = self.job_json();
        let videos: Vec<Value> = self
            .videos
            .iter()
            .map(|v| {
                let rows = v.rows();
                let planned = self.output_folder(Some(v)).map(|f| v.planned(&rows, &f)).unwrap_or_default();
                let tl = &v.movie.timeline;
                let frame_of = |t: Tick| tl.frame_index(t).map(|i| i + 1);
                let parts: Vec<Value> = v
                    .parts()
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        json!({
                            "part": i + 1,
                            "label": colours::name(v.number, i + 1),
                            "start": time_json(r.start, v.hours, frame_of(r.start)),
                            "end": time_json(r.end, v.hours, None),
                            "frames": v.frames_between(r.start, r.end),
                            "keep": r.kept,
                            "file": planned.get(i).cloned().flatten(),
                        })
                    })
                    .collect();
                json!({
                    "video": v.number,
                    "label": format!("V{}", v.number),
                    "name": v.name(),
                    "path": v.path(),
                    "format": v.movie.format.describe(),
                    "duration": time_json(v.duration(), v.hours, None),
                    "frames": tl.frames.len(),
                    "playhead": time_json(v.pos, v.hours, frame_of(v.pos)),
                    "split_points": v.points.iter().map(|&p| time_json(p, v.hours, frame_of(p))).collect::<Vec<_>>(),
                    "parts": parts,
                })
            })
            .collect();
        let mismatches = self.join_mismatches();
        let total = self.join.total();
        let hours = timefmt::shows_hours(total);
        let pieces: Vec<Value> = self
            .join
            .pieces
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let vh = self.index_of(p.video).is_some_and(|vi| self.videos[vi].hours);
                json!({
                    "place": i + 1,
                    "label": colours::name(p.video, p.part),
                    "video": p.video,
                    "part": p.part,
                    "from": time_json(p.start, vh, None),
                    "to": time_json(p.end, vh, None),
                    "starts_at": time_json(self.join.start_of(i), hours, None),
                    "length": time_json(self.join.shown(i), hours, None),
                    "recorded_fps": (1000.0 / p.frame.seconds().max(1e-9)).round() / 1000.0,
                    "speed": self.join.speed(i),
                    "sound": !self.join.retimed(i),
                    "mismatch": mismatches[i],
                })
            })
            .collect();
        let empty = self.join.is_empty();
        let join = json!({
            "parts": pieces,
            "length": time_json(total, hours, None),
            "playhead": time_json(self.jpos, hours, (!empty).then(|| self.joined_frame())),
            "rate": {
                "choice": rate_name(self.settings.join_rate),
                "custom_fps": self.settings.custom_fps,
                "rates_differ": self.join.frame.is_some(),
                "fps": self.join.frame.map(|f| (1000.0 / f.seconds().max(1e-9)).round() / 1000.0),
            },
            "file": (!empty).then(|| self.join_file()),
            "why_not_export": self.why_not("export.join"),
        });
        json!({
            "mode": mode_name(self.mode),
            "shown": self.video().map(|v| v.number),
            "cut": if self.settings.key_frames_only { "keyframe" } else { "exact" },
            "save_folder": self.settings.save_dir,
            "videos": videos,
            "join": join,
            "export": export,
            "window": !self.agents.headless,
        })
    }

    pub(super) fn job_json(&mut self) -> Value {
        let ctx = self.ctx.clone();
        self.poll_job(&ctx);
        match &self.job {
            Some(j) => {
                let p = &j.progress;
                let current = p.current.lock().map(|c| c.clone()).unwrap_or_default();
                json!({
                    "running": true,
                    "kind": kind_name(j.kind),
                    "done": p.done.load(std::sync::atomic::Ordering::Relaxed),
                    "total": p.total.load(std::sync::atomic::Ordering::Relaxed),
                    "fraction": p.fraction(),
                    "file": current,
                    "files": j.files,
                })
            }
            None => json!({"running": false, "last": self.status.as_ref().map(status_json)}),
        }
    }

    /// The video `params` names by `video` number, or the one shown.
    pub(super) fn named_video(&self, params: &Value) -> Result<usize, String> {
        match params.get("video").and_then(Value::as_u64) {
            Some(n) => self.index_of(n as usize).ok_or_else(|| format!("V{n} is not open")),
            None if self.videos.is_empty() => Err("no video is open: run file.open first".into()),
            None => Ok(self.active.min(self.videos.len() - 1)),
        }
    }

    pub(super) fn video_json(&self, params: &Value) -> Result<Value, String> {
        if let Some(p) = params.get("path").and_then(Value::as_str) {
            let path = Path::new(p);
            if !path.is_absolute() {
                return Err("`path` must be an absolute path".into());
            }
            let movie = Movie::open(path)?;
            return Ok(facts(&movie, crate::files::len(path).unwrap_or(0), None));
        }
        let v = &self.videos[self.named_video(params)?];
        Ok(facts(&v.movie, v.bytes, Some(v.number)))
    }

    pub(super) fn frames_json(&self, params: &Value) -> Result<Value, String> {
        let v = &self.videos[self.named_video(params)?];
        let tl = &v.movie.timeline;
        let resolve = |key: &str| -> Result<Option<Tick>, String> {
            let Some(a) = params.get(key).filter(|a| !a.is_null()) else { return Ok(None) };
            match parse_at(a).map_err(|e| format!("`{key}` {e}"))? {
                At::Time(t) => Ok(Some(t)),
                At::Frame(n) => tl.frames.get(n - 1).copied().map(Some).ok_or_else(|| format!("V{} has {} frames", v.number, tl.frames.len())),
            }
        };
        let from = resolve("from")?.unwrap_or(Tick::ZERO);
        let to = resolve("to")?.unwrap_or(tl.duration);
        let keyframes = params.get("keyframes").and_then(Value::as_bool).unwrap_or(false);
        let list = if keyframes { &tl.keyframes } else { &tl.frames };
        let (lo, hi) = (list.partition_point(|&f| f < from), list.partition_point(|&f| f <= to));
        let count = hi.saturating_sub(lo);
        let frames: Vec<Value> = list[lo..hi]
            .iter()
            .take(MAX_FRAMES)
            .map(|&t| {
                let mut f = time_json(t, v.hours, tl.frame_index(t).map(|i| i + 1));
                f["keyframe"] = json!(tl.keyframes.binary_search(&t).is_ok());
                f
            })
            .collect();
        Ok(json!({"video": v.number, "frames": frames, "count": count, "more": count > MAX_FRAMES}))
    }

    pub(super) fn frame_picture(&self, params: &Value) -> Result<Value, String> {
        let width = params.get("width").and_then(Value::as_u64).map_or(WIDTH, |w| w.min(u64::from(MAX_WIDTH)) as u32);
        let joined = params.get("joined").and_then(Value::as_bool).unwrap_or(self.mode == Mode::Join && params.get("video").is_none());
        let at = params.get("at").filter(|a| !a.is_null()).map(parse_at).transpose().map_err(|e| format!("`at` {e}"))?;
        let (vi, start, joined_at) = if joined {
            if self.join.is_empty() {
                return Err("the join is empty: run join.add first".into());
            }
            let t = match at {
                Some(at) => self.joined_time(at)?,
                None => self.jpos,
            };
            let (i, off) = self.join.at(t.clamp(Tick::ZERO, self.join.total())).ok_or("no part is at that time")?;
            let (vi, f) = self.frame_in(i, off).ok_or("that part's video is not open")?;
            (vi, f, Some(self.join.start_of(i) + self.join.joined(i, (f - self.join.pieces[i].start).max(Tick::ZERO))))
        } else {
            let vi = self.named_video(params)?;
            let v = &self.videos[vi];
            let t = match at {
                Some(At::Time(t)) => v.movie.timeline.frame_start(t.clamp(Tick::ZERO, v.duration())),
                Some(At::Frame(n)) => v.movie.timeline.frames.get(n - 1).copied().ok_or_else(|| format!("V{} has {} frames", v.number, v.movie.timeline.frames.len()))?,
                None => v.pos,
            };
            (vi, t, None)
        };
        let v = &self.videos[vi];
        let (data, w, h) = render(&v.movie, start, width)?;
        let frame = v.movie.timeline.frame_index(start).map(|i| i + 1);
        let mut text = format!("V{} {}, frame {}", v.number, v.fmt(start), frame.map_or_else(|| "?".into(), crate::app::grouped));
        let mut reply = json!({"mime": "image/jpeg", "data": craft_mcp_server::base64(&data), "width": w, "height": h, "video": v.number, "time": time_json(start, v.hours, frame)});
        if let Some(t) = joined_at {
            text = format!("the joined video at {}: {text}", self.jfmt(t));
            reply["joined_time"] = time_json(t, timefmt::shows_hours(self.join.total()), None);
        }
        reply["text"] = json!(text);
        Ok(reply)
    }

    pub(super) fn ui_json(&self) -> Value {
        let dialog = match &self.dialog {
            Dialog::None => None,
            Dialog::Keys => Some("Keys".to_owned()),
            Dialog::About => Some("About".to_owned()),
            Dialog::Licences => Some("Licences".to_owned()),
            Dialog::Language => Some("Language".to_owned()),
            Dialog::Updates(_) => Some("Check for updates".to_owned()),
            Dialog::Message { title, .. } => Some(title.clone()),
            #[cfg(target_os = "android")]
            Dialog::Confirm { title, .. } => Some(title.clone()),
        };
        let size = self.ctx.content_rect().size();
        json!({
            "mode": mode_name(self.mode),
            "shown": self.video().map(|v| v.number),
            "tabs": self.videos.iter().map(|v| json!({"id": format!("tabs.V{}", v.number), "name": v.name()})).collect::<Vec<_>>(),
            "playhead": self.playhead_json(),
            "playing": self.playing.is_some() || self.jplaying.is_some(),
            "tape": self.notice().map(|(text, _)| text),
            "dialog": dialog,
            "exporting": self.job.is_some(),
            "status": self.status_text(),
            "size": [size.x, size.y],
            "elements": self.agents.elements.len(),
        })
    }
}
