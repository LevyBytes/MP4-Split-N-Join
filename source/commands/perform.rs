//! Running commands on the app: whether each can run now, and what each does.

use super::*;

impl App {
    /// Why command `id` cannot run now (`None` when it can), whatever its arguments.
    pub fn why_not(&self, id: &str) -> Option<String> {
        let busy = self.job.is_some();
        let none = self.videos.is_empty();
        let edits = matches!(id.split('.').next(), Some("file" | "split" | "join" | "export" | "session")) && id != "export.cancel";
        if busy && edits {
            return Some("an export is running: wait for it, or run export.cancel".into());
        }
        let open_first = || Some("no video is open: run file.open first".to_owned());
        match id {
            "file.close" | "video.select" | "mode.join" | "mode.split" | "join.add" if none => open_first(),
            "split.here" | "split.remove" | "split.keep" | "split.skip" if none => open_first(),
            "join.move" | "join.remove" if self.join.is_empty() => Some("the join is empty: run join.add first".into()),
            "play.seek" | "play.step" | "play.jump" | "play.toggle" if none => open_first(),
            "play.seek" | "play.step" | "play.jump" | "play.toggle" if self.mode == Mode::Join && self.join.is_empty() => Some("the join is empty: run join.add first, or mode.split".into()),
            "play.toggle" if self.agents.headless => Some("playing needs the window: start it with --control and use the bridge".into()),
            "export.split" | "session.export" if none => open_first(),
            "export.join" if self.join.is_empty() => Some("the join is empty: run join.add first".into()),
            "export.join" => self.join_mismatches().iter().position(Option::is_some).map(|i| {
                let p = self.join.pieces[i];
                format!("{} does not match the other parts: take it out with join.remove place={}", crate::colours::name(p.video, p.part), i + 1)
            }),
            "export.cancel" if !busy => Some("no export is running".into()),
            _ => None,
        }
    }

    /// Run `cmd` as its button or key does; `Err` says why it did not run. The reply says what it
    /// did.
    pub fn run(&mut self, cmd: Command) -> Result<Value, String> {
        if let Some(why) = self.why_not(cmd.id()) {
            return Err(why);
        }
        let reply = self.perform(cmd);
        self.follow_join_rate();
        reply
    }

    /// Run `cmd` for a button or key: it is enabled already, so a refusal changes nothing.
    pub(crate) fn press(&mut self, cmd: Command) {
        let _ = self.run(cmd);
    }

    /// The tab place of video `number`, or why there is none.
    pub(super) fn place_of(&self, number: usize) -> Result<usize, String> {
        self.index_of(number).ok_or_else(|| {
            let open: Vec<String> = self.videos.iter().map(|v| format!("V{}", v.number)).collect();
            format!("V{number} is not open; open videos: {}", if open.is_empty() { "none".into() } else { open.join(", ") })
        })
    }

    /// Show `video` when given; otherwise the video shown must be in Split mode.
    pub(super) fn split_target(&mut self, video: Option<usize>) -> Result<(), String> {
        match video {
            Some(n) => {
                let i = self.place_of(n)?;
                if self.mode != Mode::Split || self.active != i {
                    self.activate(i);
                }
                Ok(())
            }
            None if self.mode == Mode::Join => Err("Join mode shows the joined video: give `video`, or run mode.split".into()),
            None => Ok(()),
        }
    }

    /// The time `at` names in the video shown.
    pub(super) fn video_time(&self, at: At) -> Result<Tick, String> {
        let v = self.video().ok_or("no video is shown")?;
        match at {
            At::Time(t) => Ok(t),
            At::Frame(n) => v.movie.timeline.frames.get(n - 1).copied().ok_or_else(|| format!("V{} has {} frames", v.number, v.movie.timeline.frames.len())),
        }
    }

    /// The joined time `at` names.
    pub(crate) fn joined_time(&self, at: At) -> Result<Tick, String> {
        match at {
            At::Time(t) => Ok(t),
            At::Frame(n) => {
                let mut left = n - 1;
                for (i, p) in self.join.pieces.iter().enumerate() {
                    let Some(vi) = self.index_of(p.video) else { continue };
                    let v = &self.videos[vi];
                    let count = v.frames_between(p.start, p.end);
                    if left < count {
                        let first = v.movie.timeline.frames.partition_point(|&f| f < p.start);
                        let src = v.movie.timeline.frames[first + left];
                        return Ok(self.join.start_of(i) + self.join.joined(i, src - p.start));
                    }
                    left -= count;
                }
                Err(format!("the joined video has {} frames", n - 1 - left))
            }
        }
    }

    /// The frame number (from 1) at `t` in the video shown.
    pub(super) fn frame_number(&self, t: Tick) -> Option<usize> {
        self.video().and_then(|v| v.movie.timeline.frame_index(t)).map(|i| i + 1)
    }

    /// Where the playhead is now, in the mode shown.
    pub(crate) fn playhead_json(&self) -> Value {
        match self.mode {
            Mode::Split => self.video().map_or(Value::Null, |v| time_json(v.pos, v.hours, self.frame_number(v.pos))),
            Mode::Join => time_json(self.jpos, timefmt::shows_hours(self.join.total()), (!self.join.is_empty()).then(|| self.joined_frame())),
        }
    }

    pub(super) fn perform(&mut self, cmd: Command) -> Result<Value, String> {
        match cmd {
            Command::FileOpen { path } => {
                let number = self.open_video(&path)?;
                let v = &self.videos[self.place_of(number)?];
                Ok(json!({"video": number, "name": v.name(), "frames": v.movie.timeline.frames.len(), "duration": time_json(v.duration(), v.hours, None), "format": v.movie.format.describe()}))
            }
            Command::FileClose { video, remove_from_join } => {
                let i = match video {
                    Some(n) => self.place_of(n)?,
                    None => self.active.min(self.videos.len() - 1),
                };
                let number = self.videos[i].number;
                let joined = self.join.count_of(number);
                if joined > 0 && !remove_from_join {
                    return Err(format!("V{number} has {joined} part{} in the join: pass `remove_from_join: true` to close it and take {} out", if joined == 1 { "" } else { "s" }, if joined == 1 { "it" } else { "them" }));
                }
                self.close_video(i);
                Ok(json!({"closed": number, "removed_from_join": joined}))
            }
            Command::VideoSelect { video } => {
                let i = self.place_of(video)?;
                self.activate(i);
                Ok(json!({"shown": video, "playhead": self.playhead_json()}))
            }
            Command::SplitHere { video, at } => {
                self.split_target(video)?;
                if let Some(at) = at {
                    let t = self.video_time(at)?;
                    self.seek(t);
                }
                let v = self.video().ok_or("no video is shown")?;
                let pos = v.pos;
                if pos <= Tick::ZERO || pos >= v.duration() {
                    return Err("a split point cannot be at the very start or end".into());
                }
                if v.points.contains(&pos) {
                    return Err(format!("there is a split point at {} already", v.fmt(pos)));
                }
                self.add_point();
                let v = self.video().ok_or("no video is shown")?;
                Ok(json!({"video": v.number, "point": time_json(pos, v.hours, self.frame_number(pos)), "parts": v.rows().len()}))
            }
            Command::SplitRemove { video, point } => {
                self.split_target(video)?;
                let v = self.video().ok_or("no video is shown")?;
                let count = v.points.len();
                match point {
                    Some(n) if n > count => return Err(format!("V{} has {count} split point{}", v.number, if count == 1 { "" } else { "s" })),
                    Some(n) => self.apply(crate::app::Action::Join(n - 1)),
                    None => self.apply(crate::app::Action::RemoveAll),
                }
                let v = self.video().ok_or("no video is shown")?;
                Ok(json!({"video": v.number, "points": v.points.len(), "parts": v.rows().len()}))
            }
            Command::SplitKeep { video, part, keep } => {
                self.split_target(video)?;
                let v = self.video().ok_or("no video is shown")?;
                let rows = v.rows();
                if rows.is_empty() {
                    return Err(format!("V{} has no split points yet: the whole video is the one part", v.number));
                }
                let i = match part {
                    Some(n) if n > rows.len() => return Err(format!("V{} has {} parts", v.number, rows.len())),
                    Some(n) => n - 1,
                    None => v.current_part(&rows).unwrap_or(0),
                };
                if rows[i].kept != keep {
                    self.apply(crate::app::Action::Toggle(rows[i].end));
                }
                let v = self.video().ok_or("no video is shown")?;
                Ok(json!({"video": v.number, "part": i + 1, "keep": keep, "kept": v.rows().iter().filter(|r| r.kept).count()}))
            }
            Command::Cut { keyframes } => {
                self.set_key_frames(keyframes);
                Ok(json!({"cut": if keyframes { "keyframe" } else { "exact" }}))
            }
            Command::Mode(mode) => {
                self.set_mode(mode);
                Ok(json!({"mode": mode_name(self.mode), "playhead": self.playhead_json()}))
            }
            Command::JoinAdd { video, part } => {
                let v = &self.videos[self.place_of(video)?];
                let parts = v.parts();
                let row = parts.get(part - 1).ok_or_else(|| format!("V{video} has {} part{}", parts.len(), if parts.len() == 1 { "" } else { "s" }))?;
                if !row.kept {
                    return Err(format!("{} is skipped in Split Parts: run split.keep for it first", crate::colours::name(video, part)));
                }
                let piece = Piece { video, part, start: row.start, end: row.end, frame: v.movie.timeline.frame_length() };
                self.add_piece(piece);
                Ok(json!({"added": crate::colours::name(video, part), "place": self.join.len(), "parts": self.join.len()}))
            }
            Command::JoinMove { from, to } => {
                let n = self.join.len();
                if from > n || to > n {
                    return Err(format!("the join has {n} part{}", if n == 1 { "" } else { "s" }));
                }
                let (f, t) = (from - 1, to - 1);
                if f != t {
                    self.move_piece(f, if t > f { t + 1 } else { t });
                }
                Ok(json!({"order": self.join.pieces.iter().map(|p| crate::colours::name(p.video, p.part)).collect::<Vec<_>>()}))
            }
            Command::JoinRemove { place } => {
                let n = self.join.len();
                let i = match place {
                    Some(p) if p > n => return Err(format!("the join has {n} part{}", if n == 1 { "" } else { "s" })),
                    Some(p) => p - 1,
                    None => self.selected().ok_or("no part is at the join's playhead")?,
                };
                let p = self.join.pieces[i];
                self.remove_piece(i);
                Ok(json!({"removed": crate::colours::name(p.video, p.part), "parts": self.join.len()}))
            }
            Command::JoinRate { rate, fps } => {
                self.settings.join_rate = rate;
                if let Some(f) = fps {
                    self.settings.custom_fps = f;
                }
                self.follow_join_rate();
                Ok(json!({"rate": rate_name(rate), "fps": self.join.frame.map(|f| 1.0 / f.seconds().max(1e-9)), "differs": self.join.frame.is_some()}))
            }
            Command::PlaySeek { at } => {
                match self.mode {
                    Mode::Split => {
                        let t = self.video_time(at)?;
                        self.seek(t);
                    }
                    Mode::Join => {
                        let t = self.joined_time(at)?;
                        self.jseek(t);
                    }
                }
                Ok(json!({"playhead": self.playhead_json()}))
            }
            Command::PlayStep { frames, seconds } => {
                match self.mode {
                    Mode::Split if seconds != 0 => self.nudge_seconds(seconds),
                    Mode::Split => self.step(frames),
                    Mode::Join if seconds != 0 => self.jnudge(seconds),
                    Mode::Join => {
                        for _ in 0..frames.unsigned_abs() {
                            self.jstep(frames.signum());
                        }
                    }
                }
                Ok(json!({"playhead": self.playhead_json()}))
            }
            Command::PlayJump { forward } => {
                match self.mode {
                    Mode::Split => self.jump_split(forward),
                    Mode::Join => self.jump_seam(forward),
                }
                Ok(json!({"playhead": self.playhead_json()}))
            }
            Command::PlayToggle => {
                self.toggle_play();
                Ok(json!({"playing": self.playing.is_some() || self.jplaying.is_some()}))
            }
            Command::ExportSplit { video, folder, replace } => {
                if let Some(n) = video {
                    let i = self.place_of(n)?;
                    if self.mode != Mode::Split || self.active != i {
                        self.activate(i);
                    }
                }
                let v = self.video().ok_or("no video is shown")?;
                if !v.rows().iter().any(|r| r.kept) {
                    return Err(format!("V{} has no kept part: add split points (split.here) and keep at least one part", v.number));
                }
                let folder = match folder {
                    Some(f) => f,
                    None => self.output_folder(self.video()).ok_or("no folder to write to")?,
                };
                crate::files::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
                let existing = self.split_files(&folder).into_iter().filter(|p| crate::files::exists(p)).collect::<Vec<_>>();
                if !existing.is_empty() && !replace {
                    return Err(exists_message(&existing, &folder));
                }
                let files = self.start_split(folder)?;
                Ok(json!({"writing": files}))
            }
            Command::ExportJoin { path, replace } => {
                let out = match path {
                    Some(p) => p,
                    None => self.join_file(),
                };
                if crate::files::exists(&out) && !replace {
                    return Err(exists_message(std::slice::from_ref(&out), out.parent().unwrap_or(Path::new(""))));
                }
                if let Some(parent) = out.parent() {
                    crate::files::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                self.start_join(out.clone())?;
                Ok(json!({"writing": [out]}))
            }
            Command::ExportCancel => {
                self.cancel();
                Ok(json!({"cancelling": true}))
            }
            Command::SessionExport { path, replace } => {
                let s = self.session().ok_or("no video is open: run file.open first")?;
                if crate::files::exists(&path) && !replace {
                    return Err(exists_message(std::slice::from_ref(&path), path.parent().unwrap_or(Path::new(""))));
                }
                if let Some(parent) = path.parent() {
                    crate::files::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                s.write(&path)?;
                Ok(json!({"written": path, "videos": s.videos.len(), "join": s.join.len()}))
            }
            Command::SessionImport { path } => self.import_session(&path).map(|r| r.json()),
        }
    }
}

pub(super) fn exists_message(existing: &[PathBuf], folder: &Path) -> String {
    let names: Vec<String> = existing.iter().map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).collect();
    format!("{} already in {}: {}. Pass `replace: true` to replace {}", if names.len() == 1 { "this file is" } else { "these files are" }, folder.display(), names.join(", "), if names.len() == 1 { "it" } else { "them" })
}
