//! Split mode's playhead and playback, and its split points and parts.

use super::*;

impl App {
    /// Go to the frame shown at `t` (the keyframe at or before it when cutting at keyframes).
    pub(crate) fn seek(&mut self, t: Tick) {
        let k = self.settings.key_frames_only;
        let Some(v) = self.video() else { return };
        let pos = v.snap(t, k);
        self.go_to(pos);
    }

    pub(crate) fn go_to(&mut self, pos: Tick) {
        let playing = self.playing.is_some();
        let Some(v) = self.video_mut() else { return };
        v.pos = pos;
        let text = v.fmt(pos);
        if !playing {
            v.player.show(pos);
        }
        self.time_text = text;
        if playing {
            self.start_playing();
        }
    }

    /// One frame (one keyframe when cutting at keyframes) back or forward; pauses.
    pub(crate) fn step(&mut self, delta: i64) {
        self.pause();
        let k = self.settings.key_frames_only;
        let Some(v) = self.video() else { return };
        let tl = &v.movie.timeline;
        let pos = if k { tl.step_keyframe(v.pos, delta) } else { tl.step(v.pos, delta) };
        self.go_to(pos);
    }

    /// To the split point before or after the playhead: the first or last frame when there is
    /// none that way. Pauses.
    pub fn jump_split(&mut self, forward: bool) {
        self.pause();
        let Some(v) = self.video() else { return };
        let frames = &v.movie.timeline.frames;
        let (first, last) = (frames.first().copied().unwrap_or(Tick::ZERO), frames.last().copied().unwrap_or(Tick::ZERO));
        let target = if forward { v.points.iter().copied().find(|&p| p > v.pos).unwrap_or(last) } else { v.points.iter().rev().copied().find(|&p| p < v.pos).unwrap_or(first) };
        self.go_to(target);
    }

    /// The mouse wheel over the picture or the bar under it: `notches` away from the user go back,
    /// toward the user forward, a tenth of what the detail strip shows a notch (its zoom: a second
    /// of a ten second strip), always at least a frame (a keyframe when cutting at keyframes).
    /// Pauses, as stepping does.
    pub(crate) fn scroll_playhead(&mut self, notches: i32) {
        if self.mode == Mode::Join {
            self.scroll_join(notches);
            return;
        }
        self.pause();
        let k = self.settings.key_frames_only;
        let Some(v) = self.video() else { return };
        let tl = &v.movie.timeline;
        let forward = notches < 0;
        let by = Tick(span_length(v.span, tl.duration).0 / 10 * i64::from(notches.unsigned_abs()));
        let target = if forward { v.pos + by } else { v.pos - by };
        let mut pos = v.snap(target.clamp(Tick::ZERO, tl.duration), k);
        if (forward && pos <= v.pos) || (!forward && pos >= v.pos) {
            let delta = if forward { 1 } else { -1 };
            pos = if k { tl.step_keyframe(v.pos, delta) } else { tl.step(v.pos, delta) };
        }
        self.go_to(pos);
    }

    pub(crate) fn nudge_seconds(&mut self, seconds: i64) {
        let k = self.settings.key_frames_only;
        let Some(v) = self.video() else { return };
        let target = v.pos + Tick::from_units(seconds, 1);
        if k && seconds > 0 && v.movie.timeline.keyframe_at_or_before(target) <= v.pos {
            // keyframes further apart than the step: still move forward
            let next = v.movie.timeline.step_keyframe(v.pos, 1);
            self.go_to(next);
        } else {
            self.seek(target);
        }
    }

    pub(crate) fn set_key_frames(&mut self, on: bool) {
        if self.settings.key_frames_only != on {
            self.settings.key_frames_only = on;
            if let Some(pos) = self.video().map(|v| v.pos) {
                self.seek(pos);
            }
        }
    }

    pub(super) fn start_playing(&mut self) {
        let Some(v) = self.videos.get_mut(self.active) else { return };
        let tl = v.movie.timeline.clone();
        let mut from = tl.frame_index(v.pos).unwrap_or(0);
        if from + 1 >= tl.frames.len() {
            from = 0; // at the end: play from the start
        }
        let start = tl.frames[from];
        self.playing = None; // stop the old sound before starting the new
        let sound = Sound::start(&v.movie.source, start);
        v.player.play(from, start);
        self.playing = Some(Playing { sound, from: start, began: Instant::now() });
    }

    /// Stop playing, in either mode.
    pub(crate) fn pause(&mut self) {
        if self.playing.take().is_some()
            && let Some(v) = self.videos.get_mut(self.active)
        {
            v.player.pause();
        }
        self.pause_join();
    }

    pub(crate) fn toggle_play(&mut self) {
        match self.mode {
            Mode::Join => self.toggle_join_play(),
            Mode::Split if self.playing.is_some() => self.pause(),
            Mode::Split if self.video().is_some() => self.start_playing(),
            Mode::Split => {}
        }
    }

    /// Follow the clock while playing; take the answer to a seek otherwise.
    pub(super) fn advance(&mut self, ctx: &egui::Context) {
        if self.mode == Mode::Join {
            self.advance_join(ctx);
            return;
        }
        let Some(v) = self.videos.get_mut(self.active) else { return };
        let picture = if let Some(playing) = &self.playing {
            let now = playing.sound.as_ref().map_or_else(|| playing.from + Tick::from_seconds_f64(playing.began.elapsed().as_secs_f64()), Sound::position);
            v.player.set_now(now);
            let p = v.player.take(Some(now));
            if v.player.finished() {
                self.playing = None;
            } else {
                ctx.request_repaint();
            }
            p
        } else {
            v.player.take(None)
        };
        if let Some(p) = picture {
            if self.playing.is_some() {
                v.pos = p.time;
                self.time_text = v.fmt(p.time);
            }
            match &mut v.texture {
                Some(t) => t.set(p.image, TextureOptions::LINEAR),
                None => v.texture = Some(ctx.load_texture(format!("video-{}", v.number), p.image, TextureOptions::LINEAR)),
            }
        }
    }

    // ---- parts (Split mode) -----------------------------------------------------------------

    /// Split at the frame shown.
    pub fn add_point(&mut self) {
        let busy = self.job.is_some();
        let Some(v) = self.video_mut() else { return };
        if busy || v.pos <= Tick::ZERO || v.pos >= v.duration() || v.points.contains(&v.pos) {
            return;
        }
        let pos = v.pos;
        v.points.push(pos);
        v.points.sort_unstable();
    }

    /// Keep or skip the part the playhead is in (split.keep or split.skip).
    pub fn toggle_current(&mut self) {
        let Some(v) = self.video() else { return };
        let rows = v.rows();
        if let Some(i) = v.current_part(&rows) {
            self.press(Command::SplitKeep { video: None, part: Some(i + 1), keep: !rows[i].kept });
        }
    }

    pub(crate) fn apply(&mut self, action: Action) {
        if self.job.is_some() {
            return;
        }
        let Some(v) = self.video_mut() else { return };
        match action {
            Action::Toggle(end) => {
                if !v.skipped.remove(&end.0) {
                    v.skipped.insert(end.0);
                }
            }
            Action::Join(i) => {
                if i < v.points.len() {
                    v.points.remove(i);
                }
            }
            Action::RemoveAll => v.points.clear(),
        }
    }
}
