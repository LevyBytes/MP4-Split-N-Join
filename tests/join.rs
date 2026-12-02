//! Join parts of ffmpeg-made recordings and check the joined file with ffmpeg: it decodes without
//! errors and shows exactly the source frames of each part in order (compared by the MD5 of every
//! decoded frame), with audio as long as the parts together. The window's own player opens the
//! joined file and plays it back showing those frames, and splitting the joined file keeps exactly
//! the frames shown, across seams too, with the sound in step. A part in another format is
//! refused, and Cancel leaves no file.
//!
//! Needs `ffmpeg` and `ffprobe` on PATH; without them the tests say so and pass.
//!
//! `agents/` runs the program as agents do (`--mcp`, and the terminal's words); it shares these
//! recordings, and this test program, so the build folder holds no program more.

mod agents;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use filmcraft_media::MediaSource;
use filmcraft_time::Tick;
use mp4splitnjoin::player::{Movie, Player};
use mp4splitnjoin::split::{Clip, Part, Progress, SplitError, join, join_at, split};
use mp4splitnjoin::timeline::Timeline;

/// Whether `name` (ffmpeg, ffprobe) runs. Without it the tests that need it say so and pass, except
/// on CI (where `CI` is set, as GitHub Actions sets it): there it fails them.
fn tool(name: &str) -> bool {
    let found = hidden(Command::new(name).arg("-version")).output().is_ok_and(|o| o.status.success());
    assert!(found || std::env::var_os("CI").is_none(), "{name} is not on PATH, and on CI the tests that need it must run");
    found
}

/// Child processes start without a window.
fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn dir() -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("join");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// 12 s of `pattern` at `size` and `rate`, a keyframe every 2 s, H.264 with B-frames, AAC 48 kHz.
fn fixture(name: &str, pattern: &str, size: &str, rate: u32, tone: u32) -> PathBuf {
    // tests run in parallel and share fixtures: make each one once
    static MAKING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _making = MAKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let out = dir().join(name);
    if out.exists() {
        return out;
    }
    let video = format!("{pattern}=size={size}:rate={rate}:duration=12");
    let sound = format!("sine=frequency={tone}:sample_rate=48000:duration=12");
    let gop = (rate * 2).to_string();
    let st = hidden(Command::new("ffmpeg").args(["-y", "-v", "error", "-f", "lavfi", "-i", &video, "-f", "lavfi", "-i", &sound]).args(["-map", "0:v", "-map", "1:a", "-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-g", &gop, "-keyint_min", &gop, "-sc_threshold", "0", "-bf", "2", "-c:a", "aac", "-b:a", "128k"])).arg(&out).status().unwrap();
    assert!(st.success(), "ffmpeg failed making {name}");
    out
}

/// Two recordings that join (same settings, different pictures and sound).
fn pair() -> (PathBuf, PathBuf) {
    (fixture("a.mp4", "testsrc2", "1280x720", 60, 440), fixture("b.mp4", "testsrc", "1280x720", 60, 660))
}

/// MD5 of every decoded video frame, in presentation order.
fn frame_md5s(path: &Path) -> Vec<String> {
    let o = hidden(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-map", "0:v:0", "-fps_mode", "passthrough", "-f", "framemd5", "-"])).output().unwrap();
    assert!(o.status.success(), "framemd5 of {}", path.display());
    String::from_utf8_lossy(&o.stdout).lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.rsplit(',').next().map(|m| m.trim().to_string())).collect()
}

/// The presentation time of every decoded video frame, in ffmpeg's units for the stream.
fn frame_times(path: &Path) -> Vec<i64> {
    let o = hidden(Command::new("ffprobe").args(["-v", "error", "-select_streams", "v:0", "-show_entries", "frame=pts", "-of", "csv=p=0"]).arg(path)).output().unwrap();
    String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.trim().parse().ok()).collect()
}

fn decode_errors(path: &Path) -> String {
    let o = hidden(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-f", "null", "-"])).output().unwrap();
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Duration in seconds of every audio stream.
fn audio_durations(path: &Path) -> Vec<f64> {
    let o = hidden(Command::new("ffprobe").args(["-v", "error", "-select_streams", "a", "-show_entries", "stream=duration", "-of", "csv=p=0"]).arg(path)).output().unwrap();
    String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.trim().parse().ok()).collect()
}

fn timeline(path: &Path) -> Timeline {
    let reader = filmcraft_media::reader::FileReader::open(path).unwrap();
    let source = filmcraft_codecs::Mp4Source::open_reader("x.mp4", Arc::new(reader)).unwrap();
    let f = std::fs::File::open(path).unwrap();
    let file = filmcraft_isobmff::open(&f).unwrap();
    Timeline::new(&file, source.info().duration)
}

#[test]
fn joined_parts_show_exactly_their_frames_in_order() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let (ta, tb) = (timeline(&a), timeline(&b));
    let (fa, fb) = (frame_md5s(&a), frame_md5s(&b));
    assert_eq!((fa.len(), fb.len()), (ta.frames.len(), tb.frames.len()), "our frame counts match ffmpeg's");
    // frames, end exclusive: a part starting between keyframes, one on a keyframe, one to the end
    let parts: [(&Path, &Timeline, usize, usize); 4] = [(&a, &ta, 130, 400), (&b, &tb, 120, 361), (&a, &ta, 401, 402), (&a, &ta, 600, ta.frames.len())];
    let clips: Vec<Clip> = parts.iter().map(|&(input, tl, s, e)| Clip { input: input.to_path_buf(), start: tl.frames[s], end: tl.frames.get(e).copied() }).collect();
    let out = dir().join("joined.mp4");
    join(&clips, &out, &Progress::default()).unwrap();

    // ffmpeg times each edit list entry its own way: every frame must still come one frame after
    // the last, seams included (a part starting on a B-frame once came a frame early)
    let times = frame_times(&out);
    let step = times[1] - times[0];
    for (k, w) in times.windows(2).enumerate() {
        assert_eq!(w[1] - w[0], step, "frame {} of the joined file is at {}, the one before at {}", k + 1, w[1], w[0]);
    }
    let errors = decode_errors(&out);
    assert!(errors.trim().is_empty(), "{errors}");
    let mut want: Vec<String> = Vec::new();
    for &(input, _, s, e) in &parts {
        want.extend_from_slice(if input == a.as_path() { &fa[s..e] } else { &fb[s..e] });
    }
    let got = frame_md5s(&out);
    assert_eq!(got.len(), want.len(), "frame count");
    for (k, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "frame {k} of the joined file");
    }
    let length: f64 = parts.iter().map(|&(_, tl, s, e)| tl.frames.get(e).copied().unwrap_or(tl.duration).seconds() - tl.frames[s].seconds()).sum();
    let audio = audio_durations(&out);
    assert_eq!(audio.len(), 1, "one audio track");
    assert!((audio[0] - length).abs() < 0.05, "audio lasts {} s, the parts {length} s", audio[0]);
}

/// What the window shows while playing `count` frames of `movie` from frame `from`: a hash of each
/// picture, from the decoding thread the window uses, with the clock held on each frame in turn.
fn played(movie: &Movie, from: usize, count: usize) -> Vec<u64> {
    let frames = &movie.timeline.frames;
    let mut player = Player::new(movie, egui::Context::default());
    player.play(from, frames[from]);
    let mut out = Vec::with_capacity(count);
    for (k, &at) in frames.iter().enumerate().skip(from).take(count) {
        player.set_now(at);
        let began = Instant::now();
        loop {
            if let Some(p) = player.take(Some(at))
                && p.time == at
            {
                let mut h = DefaultHasher::new();
                p.image.size.hash(&mut h);
                p.image.pixels.hash(&mut h);
                out.push(h.finish());
                break;
            }
            assert!(player.error().is_none(), "{}: {:?}", movie.path.display(), player.error());
            assert!(began.elapsed() < Duration::from_secs(30), "frame {k} of {} never came", movie.path.display());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    out
}

#[test]
fn the_window_plays_the_joined_video_back_with_exactly_the_parts_frames() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let (ma, mb) = (Movie::open(&a).unwrap(), Movie::open(&b).unwrap());
    // the parts of the ffmpeg check above: two start between keyframes, one on a keyframe
    let parts: [(&Movie, usize, usize); 4] = [(&ma, 130, 400), (&mb, 120, 361), (&ma, 401, 402), (&ma, 600, ma.timeline.frames.len())];
    let clips: Vec<Clip> = parts.iter().map(|&(m, s, e)| Clip { input: m.path.clone(), start: m.timeline.frames[s], end: m.timeline.frames.get(e).copied() }).collect();
    let out = dir().join("played.mp4");
    join(&clips, &out, &Progress::default()).unwrap();

    let joined = Movie::open(&out).unwrap();
    let count: usize = parts.iter().map(|&(_, s, e)| e - s).sum();
    let listed = joined.timeline.frames.len();
    let mut want = Vec::with_capacity(count);
    for &(m, s, e) in &parts {
        want.extend(played(m, s, e - s));
    }
    let got = played(&joined, 0, count.min(listed));
    let wrong: Vec<usize> = got.iter().zip(&want).enumerate().filter(|(_, (g, w))| g != w).map(|(k, _)| k).collect();
    let seams: Vec<usize> = parts
        .iter()
        .scan(0, |at, &(_, s, e)| {
            let here = *at;
            *at += e - s;
            Some(here)
        })
        .collect();
    assert!(listed == count && wrong.is_empty(), "the window lists {listed} frames for {count}; {} of the frames it shows differ from their source (first ones: {:?}); the parts start at frames {seams:?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

#[test]
fn a_joined_video_splits_and_sounds_as_its_parts() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let (ma, mb) = (Movie::open(&a).unwrap(), Movie::open(&b).unwrap());
    let parts: [(&Movie, usize, usize); 4] = [(&ma, 130, 400), (&mb, 120, 361), (&ma, 401, 402), (&ma, 600, ma.timeline.frames.len())];
    let clips: Vec<Clip> = parts.iter().map(|&(m, s, e)| Clip { input: m.path.clone(), start: m.timeline.frames[s], end: m.timeline.frames.get(e).copied() }).collect();
    let joined_path = dir().join("resplit-source.mp4");
    join(&clips, &joined_path, &Progress::default()).unwrap();
    let joined = Movie::open(&joined_path).unwrap();

    // the source frame (file, index) of every frame of the joined video
    let source: Vec<(&Path, usize)> = parts.iter().flat_map(|&(m, s, e)| (s..e).map(move |i| (m.path.as_path(), i))).collect();
    let (fa, fb) = (frame_md5s(&a), frame_md5s(&b));
    let md5 = |(p, i): (&Path, usize)| if p == a.as_path() { fa[i].clone() } else { fb[i].clone() };
    // a part across two seams (frames 500 to 519: the end of the second part, the one-frame third,
    // the start of the fourth), and one inside the fourth
    let f = &joined.timeline.frames;
    let out = [dir().join("resplit-01.mp4"), dir().join("resplit-02.mp4")];
    let cuts = [(500, 520), (560, 600)];
    let wanted: Vec<Part> = cuts.iter().zip(&out).map(|(&(s, e), path)| Part { start: f[s], end: Some(f[e]), path: path.clone() }).collect();
    split(&joined_path, &wanted, &Progress::default()).unwrap();
    for ((s, e), path) in cuts.iter().zip(&out) {
        let errors = decode_errors(path);
        assert!(errors.trim().is_empty(), "{}: {errors}", path.display());
        let want: Vec<String> = source[*s..*e].iter().map(|&x| md5(x)).collect();
        assert_eq!(frame_md5s(path), want, "the frames of {}", path.display());
        let times = frame_times(path);
        assert!(times.windows(2).all(|w| w[1] - w[0] == times[1] - times[0]), "{} plays one frame after another: {times:?}", path.display());
        assert_eq!(Movie::open(path).unwrap().timeline.frames.len(), e - s, "frames the window lists in {}", path.display());
    }

    // the sound one second into the second and the fourth part is the sound there in its source
    let rate = 48_000u32;
    let sound = |m: &Movie, at: Tick| m.source.audio(at.to_rational_round(1, i64::from(rate)), 4_800, rate).unwrap().channels.remove(0);
    let second = Tick::from_rational(1, 1, 1);
    for &(k, j) in &[(1usize, 270usize), (3, 512)] {
        let (m, s, _) = parts[k];
        let got = sound(&joined, f[j] + second);
        let want = sound(m, m.timeline.frames[s] + second);
        let worst = got.iter().zip(&want).map(|(g, w)| (g - w).abs()).fold(0.0f32, f32::max);
        let loud = want.iter().map(|w| w.abs()).fold(0.0f32, f32::max);
        assert!(loud > 0.1 && worst < 0.01 * loud, "part {} sounds off by up to {worst} (its loudest {loud})", k + 1);
    }
}

/// The first sound track, mono at 48 kHz, as ffmpeg decodes it.
fn sound_of(path: &Path) -> Vec<f32> {
    let o = hidden(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-map", "0:a:0", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"])).output().unwrap();
    assert!(o.status.success(), "the sound of {}", path.display());
    o.stdout.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

/// The root mean square of `sound` from `from` to `to` seconds.
fn loudness(sound: &[f32], from: f64, to: f64) -> f32 {
    let (a, b) = (((from * 48_000.0) as usize).min(sound.len()), ((to * 48_000.0) as usize).min(sound.len()));
    let w = &sound[a..b];
    (w.iter().map(|x| x * x).sum::<f32>() / w.len().max(1) as f32).sqrt()
}

fn probe(path: &Path, entries: &str) -> String {
    let o = hidden(Command::new("ffprobe").args(["-v", "error", "-select_streams", "v:0", "-show_entries", entries, "-of", "csv=p=0"]).arg(path)).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

#[test]
fn parts_at_different_frame_rates_join_at_one_rate_keeping_every_frame() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    let (a, _) = pair();
    let c = fixture("c30.mp4", "testsrc", "1280x720", 30, 550);
    let (ma, mc) = (Movie::open(&a).unwrap(), Movie::open(&c).unwrap());
    assert_eq!(mc.format.mismatch(&ma.format, "V3-P1"), None, "a 30 fps H.264 recording joins a 60 fps one");
    let (fa, fc) = (frame_md5s(&a), frame_md5s(&c));
    // two seconds at 60 fps, two at 30 fps, one at 60 fps: 120, 60 and 60 frames
    let parts: [(&Movie, usize, usize); 3] = [(&ma, 130, 250), (&mc, 30, 90), (&ma, 300, 360)];
    let clips: Vec<Clip> = parts.iter().map(|&(m, s, e)| Clip { input: m.path.clone(), start: m.timeline.frames[s], end: m.timeline.frames.get(e).copied() }).collect();
    let want: Vec<String> = parts.iter().flat_map(|&(m, s, e)| if m.path == a { fa[s..e].to_vec() } else { fc[s..e].to_vec() }).collect();
    for (fps, name, level) in [(60u32, "rates-highest.mp4", "32"), (30, "rates-lowest.mp4", "32")] {
        let out = dir().join(name);
        join_at(&clips, &out, Some(Tick::from_rational(1, 1, i64::from(fps))), &Progress::default()).unwrap();
        let errors = decode_errors(&out);
        assert!(errors.trim().is_empty(), "{name}: {errors}");
        assert_eq!(frame_md5s(&out), want, "{name}: every frame, in order");
        let times = frame_times(&out);
        assert!(times.windows(2).all(|w| w[1] - w[0] == times[1] - times[0]), "{name}: one frame after another");
        assert_eq!(probe(&out, "stream=r_frame_rate,level"), format!("{level},{fps}/1"), "{name}: the header says the joined rate");
        let length = want.len() as f64 / f64::from(fps);
        let joined = Movie::open(&out).unwrap();
        assert_eq!(joined.timeline.frames.len(), want.len(), "{name}: frames the window lists");
        assert!((joined.timeline.duration.seconds() - length).abs() < 0.02, "{name}: plays {} s", joined.timeline.duration.seconds());

        // the parts at the joined rate keep their sound, a retimed one is silent; the sound lasts
        // as long as the picture, so what follows a silent part stays in step
        let sound = sound_of(&out);
        let mut at = 0.0;
        for &(m, s, e) in &parts {
            let end = at + (e - s) as f64 / f64::from(fps);
            let retimed = (m.path == a) != (fps == 60);
            let l = loudness(&sound, at + 0.1, end - 0.1);
            assert!(if retimed { l < 0.001 } else { l > 0.03 }, "{name}: {} from {at} s is {}", if retimed { "silent" } else { "sound" }, l);
            at = end;
        }
        assert!((sound.len() as f64 / 48_000.0 - length).abs() < 0.05, "{name}: sound lasts {} s, the picture {length} s", sound.len() as f64 / 48_000.0);
    }
}

#[test]
fn a_part_in_another_format_is_refused() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, _) = pair();
    let small = fixture("small30.mp4", "testsrc2", "640x360", 30, 440);
    let out = dir().join("refused.mp4");
    let _ = std::fs::remove_file(&out);
    let clips = [Clip { input: a, start: Tick::ZERO, end: None }, Clip { input: small, start: Tick::ZERO, end: None }];
    let r = join(&clips, &out, &Progress::default());
    assert!(matches!(&r, Err(SplitError::Failed(m)) if m.contains("re-encoding")), "{r:?}");
    assert!(!out.exists());
}

#[test]
fn cancelling_deletes_the_unfinished_file() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let out = dir().join("cancelled.mp4");
    let progress = Progress::default();
    progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    let clips = [Clip { input: a, start: Tick::ZERO, end: None }, Clip { input: b, start: Tick::ZERO, end: None }];
    assert_eq!(join(&clips, &out, &progress), Err(SplitError::Cancelled));
    assert!(!out.exists());
}

#[test]
fn the_output_may_not_be_one_of_the_inputs() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let (a, b) = pair();
    let before = std::fs::metadata(&a).unwrap().len();
    let clips = [Clip { input: a.clone(), start: Tick::ZERO, end: None }, Clip { input: b, start: Tick::ZERO, end: None }];
    assert!(matches!(join(&clips, &a, &Progress::default()), Err(SplitError::Failed(_))));
    assert_eq!(std::fs::metadata(&a).unwrap().len(), before, "the input is untouched");
}
