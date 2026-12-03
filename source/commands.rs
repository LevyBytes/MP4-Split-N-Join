//! The commands: everything the window's buttons and keys do to the open videos, their split
//! points, the join and the exports, each with a stable id (`split.here`, `join.add`), its
//! arguments, its keys, and whether it can run now and why not. Buttons, keys, agents (`--mcp` and
//! the `--control` bridge) and the terminal (`exec`) all run them through [`App::run`].
//!
//! `commands/perform.rs`: whether each command can run now, and what each does to the app.

use std::path::{Path, PathBuf};

use filmcraft_time::Tick;
use serde_json::{Value, json};

use crate::app::{App, Mode};
use crate::join::Piece;
use crate::settings::RateChoice;
use crate::timefmt;

mod perform;

/// What an argument holds, for its schema and its check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An absolute path.
    Path,
    /// A number from 1: a video (V2 is 2), a part, a place in the join, a split point.
    Number,
    /// A whole number that may be negative.
    Count,
    /// Seconds (`71.767`), the window's form (`"1:11.767"`) or a frame number (`"frame 4307"`).
    Time,
    Flag,
    Fps,
    Rate,
    Direction,
}

pub struct Arg {
    pub name: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub help: &'static str,
}

pub struct Spec {
    pub id: &'static str,
    pub title: &'static str,
    /// The window's keys for it, as the Keys dialog writes them ("" when a control runs it).
    pub keys: &'static str,
    pub help: &'static str,
    pub args: &'static [Arg],
    /// It writes files.
    pub writes: bool,
}

const fn arg(name: &'static str, kind: Kind, required: bool, help: &'static str) -> Arg {
    Arg { name, kind, required, help }
}

const VIDEO: Arg = arg("video", Kind::Number, false, "The video's number (V2 is 2); shows it first, as choosing its tab does. The video shown when left out (Split mode).");
const PART: Arg = arg("part", Kind::Number, false, "The part's number from 1, as Split Parts lists them; the part at the playhead when left out.");

/// Every command, in the order `command_list` gives them.
pub const SPECS: &[Spec] = &[
    Spec { id: "file.open", title: "Open a video", keys: "Ctrl+O", help: "Opens an MP4 (M4V, MOV) recording in a tab of its own and shows it in Split mode. A video already open is shown instead.", args: &[arg("path", Kind::Path, true, "Absolute path of the recording.")], writes: false },
    Spec { id: "file.close", title: "Close a video", keys: "Ctrl+W", help: "Closes a video's tab. When parts of it are in the join, `remove_from_join: true` closes it and takes them out.", args: &[arg("video", Kind::Number, false, "The video's number (V2 is 2); the video shown when left out."), arg("remove_from_join", Kind::Flag, false, "Take its parts out of the join with it.")], writes: false },
    Spec { id: "video.select", title: "Show a video", keys: "Ctrl+Tab, Ctrl+Shift+Tab", help: "Shows a video in Split mode, as choosing its tab does.", args: &[arg("video", Kind::Number, true, "The video's number (V2 is 2).")], writes: false },
    Spec { id: "split.here", title: "Split here", keys: "S", help: "Adds a split point at the frame shown (or at `at`, going there first). Cutting at keyframes, points go to the keyframe at or before.", args: &[VIDEO, arg("at", Kind::Time, false, "Where to split: seconds (71.767), \"1:11.767\" or \"frame 4307\" (from 1).")], writes: false },
    Spec { id: "split.remove", title: "Remove split points", keys: "", help: "Removes one split point (`point`, from 1 at the start) or all of them (`all: true`); the parts on each side become one.", args: &[VIDEO, arg("point", Kind::Number, false, "Which split point, from 1 at the start."), arg("all", Kind::Flag, false, "Remove every split point.")], writes: false },
    Spec { id: "split.keep", title: "Keep a part", keys: "K", help: "Marks a part Keep: Export writes it.", args: &[VIDEO, PART], writes: false },
    Spec { id: "split.skip", title: "Skip a part", keys: "K", help: "Marks a part Skip: Export leaves it out.", args: &[VIDEO, PART], writes: false },
    Spec { id: "cut.exact", title: "Cut at the exact frame", keys: "", help: "Split points and the playhead go to any frame. A part that starts between keyframes keeps its hidden lead-in pictures; nothing is re-encoded.", args: &[], writes: false },
    Spec { id: "cut.keyframe", title: "Cut at keyframes", keys: "", help: "Split points and the playhead go to keyframes only.", args: &[], writes: false },
    Spec { id: "mode.join", title: "Join mode", keys: "J", help: "Shows the joined video and Join Parts.", args: &[], writes: false },
    Spec { id: "mode.split", title: "Split mode", keys: "J", help: "Shows the video of the tab chosen and Split Parts.", args: &[], writes: false },
    Spec { id: "join.add", title: "Add a part to the join", keys: "", help: "Adds a video's part at the end of the join. A video without split points is one part, P1. A part skipped in Split Parts cannot be added (split.keep it first); one already in the join stays when it is skipped.", args: &[arg("video", Kind::Number, true, "The video's number (V2 is 2)."), arg("part", Kind::Number, true, "The part's number from 1.")], writes: false },
    Spec { id: "join.move", title: "Move a part in the join", keys: "Alt+Left, Alt+Right", help: "Moves the part at place `from` to place `to` (places from 1); the others close up.", args: &[arg("from", Kind::Number, true, "Its place in the join, from 1."), arg("to", Kind::Number, true, "The place it moves to, from 1.")], writes: false },
    Spec { id: "join.remove", title: "Take a part out of the join", keys: "Delete", help: "Takes a part out of the join.", args: &[arg("place", Kind::Number, false, "Its place in the join, from 1; the part at the join's playhead when left out.")], writes: false },
    Spec { id: "join.rate", title: "Frame rate of the joined video", keys: "", help: "When the parts were recorded at different frame rates, the joined video plays at the lowest, the highest or a custom rate: every frame stays and parts at another rate play faster or slower, without their sound.", args: &[arg("rate", Kind::Rate, true, "lowest, highest or custom."), arg("fps", Kind::Fps, false, "For custom: frames a second, 1 to 240.")], writes: false },
    Spec { id: "play.seek", title: "Go to a time", keys: "", help: "Split mode: a time in the video shown (the keyframe at or before it when cutting at keyframes). Join mode: a time in the joined video.", args: &[arg("at", Kind::Time, true, "Seconds (71.767), \"1:11.767\" or \"frame 4307\" (from 1).")], writes: false },
    Spec { id: "play.step", title: "Step", keys: "Left, Right, Shift+Left, Shift+Right", help: "Moves the playhead by frames (keyframes when cutting at keyframes) or by whole seconds; pauses.", args: &[arg("frames", Kind::Count, false, "Frames to move, negative for back; 1 when neither is given."), arg("seconds", Kind::Count, false, "Seconds to move, negative for back.")], writes: false },
    Spec { id: "play.jump", title: "To a split point or seam", keys: "Up, Down", help: "To the split point (Join mode: the seam) before or after the playhead, or the start or end when there is none that way.", args: &[arg("direction", Kind::Direction, true, "previous or next.")], writes: false },
    Spec { id: "play.toggle", title: "Play or pause", keys: "Space", help: "Plays from the playhead, with sound, or pauses. Only in the window.", args: &[], writes: false },
    Spec {
        id: "export.split",
        title: "Export the kept parts",
        keys: "",
        help: "Writes each kept part of a video to its own file (name-01.mp4, name-02.mp4 and on) without re-encoding. Files that are already there are replaced only with `replace: true`; the source video is never changed.",
        args: &[VIDEO, arg("folder", Kind::Path, false, "Absolute path of the folder to write to (made when missing); the Save to folder when left out."), arg("replace", Kind::Flag, false, "Replace files that are already there.")],
        writes: true,
    },
    Spec { id: "export.join", title: "Export the joined video", keys: "", help: "Writes the join to one file without re-encoding. A file that is already there is replaced only with `replace: true`; the source videos are never changed.", args: &[arg("path", Kind::Path, false, "Absolute path of the file to write; name-joined.mp4 (the first free name) in the Save to folder when left out."), arg("replace", Kind::Flag, false, "Replace the file if it is already there.")], writes: true },
    Spec { id: "export.cancel", title: "Cancel the export", keys: "Esc", help: "Stops the export that is running; the unfinished file is deleted.", args: &[], writes: false },
    Spec { id: "session.export", title: "Export the session", keys: "", help: "Writes the session to a JSON file: the open videos with their split points, skipped parts and playheads, the video shown, the mode and the join. A file that is already there is replaced only with `replace: true`.", args: &[arg("path", Kind::Path, true, "Absolute path of the session file to write."), arg("replace", Kind::Flag, false, "Replace the file if it is already there.")], writes: true },
    Spec { id: "session.import", title: "Import a session", keys: "", help: "Opens a session file in place of the open videos and the join. A video not where the file says is looked for by name in the session file's folder; one not found, or changed since (another size or length), is left out with its parts of the join, and the reply lists them.", args: &[arg("path", Kind::Path, true, "Absolute path of the session file.")], writes: false },
];

pub fn spec(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|s| s.id == id)
}

/// A time an argument names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Time(Tick),
    /// A frame number, from 1.
    Frame(usize),
}

/// One command with its arguments.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    FileOpen {
        path: PathBuf,
    },
    FileClose {
        video: Option<usize>,
        remove_from_join: bool,
    },
    VideoSelect {
        video: usize,
    },
    SplitHere {
        video: Option<usize>,
        at: Option<At>,
    },
    /// `point` from 1; `None`: every one.
    SplitRemove {
        video: Option<usize>,
        point: Option<usize>,
    },
    SplitKeep {
        video: Option<usize>,
        part: Option<usize>,
        keep: bool,
    },
    Cut {
        keyframes: bool,
    },
    Mode(Mode),
    JoinAdd {
        video: usize,
        part: usize,
    },
    /// Places from 1.
    JoinMove {
        from: usize,
        to: usize,
    },
    JoinRemove {
        place: Option<usize>,
    },
    JoinRate {
        rate: RateChoice,
        fps: Option<f64>,
    },
    PlaySeek {
        at: At,
    },
    PlayStep {
        frames: i64,
        seconds: i64,
    },
    PlayJump {
        forward: bool,
    },
    PlayToggle,
    ExportSplit {
        video: Option<usize>,
        folder: Option<PathBuf>,
        replace: bool,
    },
    ExportJoin {
        path: Option<PathBuf>,
        replace: bool,
    },
    ExportCancel,
    SessionExport {
        path: PathBuf,
        replace: bool,
    },
    SessionImport {
        path: PathBuf,
    },
}

impl Command {
    pub fn id(&self) -> &'static str {
        match self {
            Command::FileOpen { .. } => "file.open",
            Command::FileClose { .. } => "file.close",
            Command::VideoSelect { .. } => "video.select",
            Command::SplitHere { .. } => "split.here",
            Command::SplitRemove { .. } => "split.remove",
            Command::SplitKeep { keep: true, .. } => "split.keep",
            Command::SplitKeep { keep: false, .. } => "split.skip",
            Command::Cut { keyframes: false } => "cut.exact",
            Command::Cut { keyframes: true } => "cut.keyframe",
            Command::Mode(Mode::Join) => "mode.join",
            Command::Mode(Mode::Split) => "mode.split",
            Command::JoinAdd { .. } => "join.add",
            Command::JoinMove { .. } => "join.move",
            Command::JoinRemove { .. } => "join.remove",
            Command::JoinRate { .. } => "join.rate",
            Command::PlaySeek { .. } => "play.seek",
            Command::PlayStep { .. } => "play.step",
            Command::PlayJump { .. } => "play.jump",
            Command::PlayToggle => "play.toggle",
            Command::ExportSplit { .. } => "export.split",
            Command::ExportJoin { .. } => "export.join",
            Command::ExportCancel => "export.cancel",
            Command::SessionExport { .. } => "session.export",
            Command::SessionImport { .. } => "session.import",
        }
    }

    /// The command `id` with `args` (a JSON object), checked against its arguments: an unknown
    /// argument, a missing one or one of the wrong kind is refused with what it accepts.
    pub fn parse(id: &str, args: &Value) -> Result<Command, String> {
        let defs = definitions();
        if spec(id).is_none() {
            return Err(format!("unknown command `{}`; command_list lists them", id.chars().take(64).collect::<String>()));
        }
        craft_mcp_server::check_arguments(&defs, id, args)?;
        let number = |name: &str| -> Result<Option<usize>, String> {
            match args.get(name).filter(|v| !v.is_null()) {
                None => Ok(None),
                Some(v) => match v.as_u64() {
                    Some(n) if (1..=u64::from(u32::MAX)).contains(&n) => Ok(Some(n as usize)),
                    _ => Err(format!("{id}: `{name}` must be a whole number from 1")),
                },
            }
        };
        let need = |name: &str| -> Result<usize, String> { number(name)?.ok_or_else(|| format!("{id}: missing required argument `{name}`")) };
        let flag = |name: &str| args.get(name).and_then(Value::as_bool).unwrap_or(false);
        let path = |name: &str| -> Result<Option<PathBuf>, String> {
            match args.get(name).and_then(Value::as_str) {
                None => Ok(None),
                Some(s) => {
                    // on Android, a document or folder an agent's app shared, as the picker gives them
                    #[cfg(target_os = "android")]
                    if s.starts_with("content://") {
                        return Ok(Some(crate::android::docs::from_link(s)));
                    }
                    let p = PathBuf::from(s);
                    if s.trim().is_empty() || !p.is_absolute() {
                        return Err(format!("{id}: `{name}` must be an absolute path"));
                    }
                    Ok(Some(p))
                }
            }
        };
        let at = |name: &str| -> Result<Option<At>, String> { args.get(name).filter(|v| !v.is_null()).map(|v| parse_at(v).map_err(|e| format!("{id}: `{name}` {e}"))).transpose() };
        let count = |name: &str| -> Result<Option<i64>, String> {
            match args.get(name).filter(|v| !v.is_null()) {
                None => Ok(None),
                Some(v) => v.as_i64().filter(|n| n.unsigned_abs() <= 1_000_000).map(Some).ok_or_else(|| format!("{id}: `{name}` must be a whole number")),
            }
        };
        Ok(match id {
            "file.open" => Command::FileOpen { path: path("path")?.ok_or_else(|| format!("{id}: missing required argument `path`"))? },
            "file.close" => Command::FileClose { video: number("video")?, remove_from_join: flag("remove_from_join") },
            "video.select" => Command::VideoSelect { video: need("video")? },
            "split.here" => Command::SplitHere { video: number("video")?, at: at("at")? },
            "split.remove" => {
                let point = number("point")?;
                match (point, flag("all")) {
                    (Some(_), true) => return Err(format!("{id}: give `point` or `all`, not both")),
                    (None, false) => return Err(format!("{id}: give `point` (from 1) or `all: true`")),
                    _ => Command::SplitRemove { video: number("video")?, point },
                }
            }
            "split.keep" | "split.skip" => Command::SplitKeep { video: number("video")?, part: number("part")?, keep: id == "split.keep" },
            "cut.exact" | "cut.keyframe" => Command::Cut { keyframes: id == "cut.keyframe" },
            "mode.join" => Command::Mode(Mode::Join),
            "mode.split" => Command::Mode(Mode::Split),
            "join.add" => Command::JoinAdd { video: need("video")?, part: need("part")? },
            "join.move" => Command::JoinMove { from: need("from")?, to: need("to")? },
            "join.remove" => Command::JoinRemove { place: number("place")? },
            "join.rate" => {
                let rate = match args.get("rate").and_then(Value::as_str) {
                    Some("lowest") => RateChoice::Lowest,
                    Some("highest") => RateChoice::Highest,
                    _ => RateChoice::Custom,
                };
                let fps = args.get("fps").and_then(Value::as_f64);
                if let Some(f) = fps
                    && !(1.0..=240.0).contains(&f)
                {
                    return Err(format!("{id}: `fps` must be from 1 to 240"));
                }
                Command::JoinRate { rate, fps }
            }
            "play.seek" => Command::PlaySeek { at: at("at")?.ok_or_else(|| format!("{id}: missing required argument `at`"))? },
            "play.step" => {
                let (frames, seconds) = (count("frames")?, count("seconds")?);
                if frames.is_some() && seconds.is_some() {
                    return Err(format!("{id}: give `frames` or `seconds`, not both"));
                }
                Command::PlayStep { frames: frames.unwrap_or(if seconds.is_some() { 0 } else { 1 }), seconds: seconds.unwrap_or(0) }
            }
            "play.jump" => Command::PlayJump { forward: args.get("direction").and_then(Value::as_str) == Some("next") },
            "play.toggle" => Command::PlayToggle,
            "export.split" => Command::ExportSplit { video: number("video")?, folder: path("folder")?, replace: flag("replace") },
            "export.join" => Command::ExportJoin { path: path("path")?, replace: flag("replace") },
            "session.export" => Command::SessionExport { path: path("path")?.ok_or_else(|| format!("{id}: missing required argument `path`"))?, replace: flag("replace") },
            "session.import" => Command::SessionImport { path: path("path")?.ok_or_else(|| format!("{id}: missing required argument `path`"))? },
            _ => Command::ExportCancel,
        })
    }
}

/// `71.767`, `"1:11.767"`, `"71.767"` or `"frame 4307"`.
pub fn parse_at(v: &Value) -> Result<At, String> {
    if let Some(s) = v.as_f64() {
        return if (0.0..1e9).contains(&s) { Ok(At::Time(Tick::from_seconds_f64(s))) } else { Err("must be 0 seconds or more".into()) };
    }
    let text = v.as_str().unwrap_or_default().trim();
    if let Some(n) = text.strip_prefix("frame ").or_else(|| text.strip_prefix("Frame ")) {
        return match n.trim().parse::<usize>() {
            Ok(n) if n >= 1 => Ok(At::Frame(n)),
            _ => Err("must name a frame from 1, as \"frame 4307\"".into()),
        };
    }
    timefmt::parse(text).map(At::Time).ok_or_else(|| "is not a time: give seconds (71.767), \"1:11.767\" or \"frame 4307\"".into())
}

/// The JSON schema of one argument.
fn schema(a: &Arg) -> Value {
    let mut s = match a.kind {
        Kind::Path => json!({"type": "string"}),
        Kind::Number => json!({"type": "integer", "minimum": 1}),
        Kind::Count => json!({"type": "integer"}),
        Kind::Time => json!({"anyOf": [{"type": "number", "minimum": 0}, {"type": "string"}]}),
        Kind::Flag => json!({"type": "boolean"}),
        Kind::Fps => json!({"type": "number", "minimum": 1, "maximum": 240}),
        Kind::Rate => json!({"type": "string", "enum": ["lowest", "highest", "custom"]}),
        Kind::Direction => json!({"type": "string", "enum": ["previous", "next"]}),
    };
    s["description"] = json!(a.help);
    s
}

/// A command's arguments as a JSON schema object.
pub fn input_schema(s: &Spec) -> Value {
    let props: serde_json::Map<String, Value> = s.args.iter().map(|a| (a.name.to_owned(), schema(a))).collect();
    let required: Vec<&str> = s.args.iter().filter(|a| a.required).map(|a| a.name).collect();
    craft_mcp_server::object(Value::Object(props), &required)
}

/// Every command as a tool definition, for the argument check.
fn definitions() -> Vec<Value> {
    SPECS.iter().map(|s| json!({"name": s.id, "inputSchema": input_schema(s)})).collect()
}

/// A time as the replies give it: seconds, the window's form and, when known, the frame number
/// from 1.
pub fn time_json(t: Tick, hours: bool, frame: Option<usize>) -> Value {
    let mut v = json!({"seconds": (t.seconds() * 1e6).round() / 1e6, "clock": timefmt::format(t, hours)});
    if let Some(f) = frame {
        v["frame"] = json!(f);
    }
    v
}

pub fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Split => "split",
        Mode::Join => "join",
    }
}

pub fn rate_name(rate: RateChoice) -> &'static str {
    match rate {
        RateChoice::Lowest => "lowest",
        RateChoice::Highest => "highest",
        RateChoice::Custom => "custom",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_an_id_that_parses_back() {
        let samples = json!({
            "file.open": {"path": if cfg!(windows) { "C:\\v.mp4" } else { "/v.mp4" }},
            "video.select": {"video": 1},
            "split.remove": {"all": true},
            "join.add": {"video": 1, "part": 1},
            "join.move": {"from": 1, "to": 2},
            "join.rate": {"rate": "lowest"},
            "play.seek": {"at": "1:11.767"},
            "play.jump": {"direction": "next"},
            "session.export": {"path": if cfg!(windows) { "C:\\s.json" } else { "/s.json" }},
            "session.import": {"path": if cfg!(windows) { "C:\\s.json" } else { "/s.json" }},
        });
        for s in SPECS {
            let args = samples.get(s.id).cloned().unwrap_or_else(|| json!({}));
            let cmd = Command::parse(s.id, &args).unwrap_or_else(|e| panic!("{}: {e}", s.id));
            assert_eq!(cmd.id(), s.id);
        }
    }

    #[test]
    fn wrong_arguments_say_what_is_accepted() {
        let e = Command::parse("split.here", &json!({"when": 3})).unwrap_err();
        assert!(e.contains("unknown argument `when`") && e.contains("at, video"), "{e}");
        assert!(Command::parse("join.add", &json!({"video": 1})).unwrap_err().contains("`part`"));
        assert!(Command::parse("join.add", &json!({"video": 0, "part": 1})).unwrap_err().contains("from 1"));
        assert!(Command::parse("file.open", &json!({"path": "relative.mp4"})).unwrap_err().contains("absolute"));
        assert!(Command::parse("split.remove", &json!({})).unwrap_err().contains("`point`"));
        assert!(Command::parse("nope", &json!({})).unwrap_err().contains("unknown command"));
    }

    #[test]
    fn times_are_seconds_clock_text_or_frame_numbers() {
        assert_eq!(parse_at(&json!(1.5)), Ok(At::Time(Tick::from_seconds_f64(1.5))));
        assert_eq!(parse_at(&json!("1:11.767")), Ok(At::Time(timefmt::parse("1:11.767").unwrap())));
        assert_eq!(parse_at(&json!("frame 12")), Ok(At::Frame(12)));
        assert!(parse_at(&json!("frame 0")).is_err());
        assert!(parse_at(&json!(-1.0)).is_err());
        assert!(parse_at(&json!("soon")).is_err());
    }
}
