//! Split ffmpeg-made recordings and check the parts with ffmpeg: they decode without errors, and
//! each part shows exactly the source's frames between its split points (compared by the MD5 of
//! every decoded frame), with audio as long as the part.
//!
//! Needs `ffmpeg` and `ffprobe` on PATH; without them the tests say so and pass.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use filmcraft_media::MediaSource;
use filmcraft_time::Tick;
use mp4splitnjoin::split::{Part, Progress, SplitError, split};
use mp4splitnjoin::timeline::Timeline;

/// Whether `name` (ffmpeg, ffprobe) runs. Without it the tests that need it say so and pass, except
/// on CI (where `CI` is set, as GitHub Actions sets it): there it fails them.
fn tool(name: &str) -> bool {
    let found = Command::new(name).arg("-version").output().is_ok_and(|o| o.status.success());
    assert!(found || std::env::var_os("CI").is_none(), "{name} is not on PATH, and on CI the tests that need it must run");
    found
}

fn dir() -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("split");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// 12 s of 1280×720 at 60 fps (frame number burnt in), H.264 with B-frames, AAC 48 kHz.
fn fixture(name: &str, video: &[&str], extra_audio: bool) -> PathBuf {
    // tests run in parallel and share fixtures: make each one once
    static MAKING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _making = MAKING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let out = dir().join(name);
    if out.exists() {
        return out;
    }
    let mut args: Vec<String> = ["-y", "-v", "error", "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=60:duration=12", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=12"].iter().map(|s| s.to_string()).collect();
    if extra_audio {
        args.extend(["-f", "lavfi", "-i", "sine=frequency=880:sample_rate=48000:duration=12"].map(String::from));
    }
    args.extend(["-map", "0:v", "-map", "1:a"].map(String::from));
    if extra_audio {
        args.extend(["-map", "2:a"].map(String::from));
    }
    args.extend(["-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k"].map(String::from));
    args.extend(video.iter().map(|s| s.to_string()));
    args.push(out.to_string_lossy().into_owned());
    let st = Command::new("ffmpeg").args(&args).status().unwrap();
    assert!(st.success(), "ffmpeg failed making {name}");
    out
}

/// MD5 of every decoded video frame, in presentation order.
fn frame_md5s(path: &Path) -> Vec<String> {
    let o = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-map", "0:v:0", "-fps_mode", "passthrough", "-f", "framemd5", "-"]).output().unwrap();
    assert!(o.status.success(), "framemd5 of {}", path.display());
    String::from_utf8_lossy(&o.stdout).lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.rsplit(',').next().map(|m| m.trim().to_string())).collect()
}

fn decode_errors(path: &Path) -> String {
    let o = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-f", "null", "-"]).output().unwrap();
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Duration in seconds of every audio stream.
fn audio_durations(path: &Path) -> Vec<f64> {
    let o = Command::new("ffprobe").args(["-v", "error", "-select_streams", "a", "-show_entries", "stream=duration", "-of", "csv=p=0"]).arg(path).output().unwrap();
    String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.trim().parse().ok()).collect()
}

fn timeline(path: &Path) -> Timeline {
    let reader = filmcraft_media::reader::FileReader::open(path).unwrap();
    let source = filmcraft_codecs::Mp4Source::open_reader("x.mp4", Arc::new(reader)).unwrap();
    let f = std::fs::File::open(path).unwrap();
    let file = filmcraft_isobmff::open(&f).unwrap();
    Timeline::new(&file, source.info().duration)
}

/// Split `src` at the given frame indices and check every part against the source.
fn check(src: &Path, cuts: &[usize], audio_tracks: usize) {
    let tl = timeline(src);
    let all = frame_md5s(src);
    assert_eq!(all.len(), tl.frames.len(), "our frame count matches ffmpeg's for {}", src.display());
    let stem = src.file_stem().unwrap().to_string_lossy().into_owned();
    let mut bounds = vec![0];
    bounds.extend_from_slice(cuts);
    bounds.push(tl.frames.len());
    let parts: Vec<Part> = bounds.windows(2).enumerate().map(|(k, w)| Part { start: tl.frames[w[0]], end: tl.frames.get(w[1]).copied(), path: dir().join(format!("{stem}_part{:02}.mp4", k + 1)) }).collect();
    split(src, &parts, &Progress::default()).unwrap();
    // the source's audio starts at zero; it plays in a part until the part or the audio ends
    let audio_ends = audio_durations(src);
    assert_eq!(audio_ends.len(), audio_tracks, "{}: audio tracks", src.display());
    for (part, w) in parts.iter().zip(bounds.windows(2)) {
        let errors = decode_errors(&part.path);
        assert!(errors.trim().is_empty(), "{}: {errors}", part.path.display());
        let got = frame_md5s(&part.path);
        assert_eq!(got.as_slice(), &all[w[0]..w[1]], "{}: frames {}..{}", part.path.display(), w[0], w[1]);
        let end = part.end.unwrap_or(tl.duration).seconds();
        let durations = audio_durations(&part.path);
        assert_eq!(durations.len(), audio_tracks, "{}: audio tracks", part.path.display());
        for (d, audio_end) in durations.into_iter().zip(&audio_ends) {
            let want = end.min(*audio_end) - part.start.seconds();
            assert!((d - want).abs() < 0.03, "{}: audio lasts {d} s, expected {want} s", part.path.display());
        }
    }
}

#[test]
fn parts_between_keyframes_show_exactly_their_frames() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    // keyframe every 2 s, B-frames (ffmpeg writes an edit list for their delay)
    let src = fixture("gop2.mp4", &["-g", "120", "-keyint_min", "120", "-sc_threshold", "0", "-bf", "2"], false);
    check(&src, &[130, 400, 401, 600], 1);
}

#[test]
fn long_keyframe_intervals_cut_exactly() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    // one keyframe every 10 s: the old splitter's 1 s / 60 frame seek window could not reach these
    let src = fixture("gop10.mp4", &["-g", "600", "-keyint_min", "600", "-sc_threshold", "0", "-bf", "3"], false);
    check(&src, &[1, 299, 599, 600, 601], 1);
}

#[test]
fn every_audio_track_is_kept() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    let src = fixture("two_audio.mp4", &["-g", "120", "-bf", "2"], true);
    check(&src, &[90, 500], 2);
}

#[test]
fn b_frames_without_an_edit_list_line_up_with_the_player() {
    if !tool("ffmpeg") || !tool("ffprobe") {
        eprintln!("ffmpeg / ffprobe not on PATH: skipped");
        return;
    }
    let src = fixture("no_editlist.mp4", &["-g", "120", "-bf", "2", "-use_editlist", "0"], false);
    check(&src, &[45, 360], 1);
}

#[test]
fn cancelling_deletes_the_unfinished_part() {
    if !tool("ffmpeg") {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let src = fixture("gop2.mp4", &["-g", "120", "-keyint_min", "120", "-sc_threshold", "0", "-bf", "2"], false);
    let out = dir().join("cancelled.mp4");
    let progress = Progress::default();
    progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    let r = split(&src, &[Part { start: Tick::ZERO, end: None, path: out.clone() }], &progress);
    assert_eq!(r, Err(SplitError::Cancelled));
    assert!(!out.exists());
}
