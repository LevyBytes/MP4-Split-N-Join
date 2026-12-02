//! The MCP tools: a tool for each command group, with its input schema and hints.

use super::*;

pub(super) fn tool(name: &str, title: &str, desc: &str, schema: Value, read_only: bool, destructive: bool) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": desc,
        "inputSchema": schema,
        "annotations": {"title": title, "readOnlyHint": read_only, "destructiveHint": destructive, "idempotentHint": read_only, "openWorldHint": false},
    })
}

pub(super) fn prop(kind: &str, desc: &str) -> Value {
    json!({"type": kind, "description": desc})
}

pub(super) fn time(desc: &str) -> Value {
    json!({"anyOf": [{"type": "number", "minimum": 0}, {"type": "string"}], "description": desc})
}

/// Every tool, in a fixed order; the window's only through the bridge.
pub fn tools(window: bool) -> Vec<Value> {
    let mut list = vec![
        tool("command_list", "List the commands", "Every command MP4 Split N Join runs (the same its buttons and keys run): id, title, keys, arguments, whether it can run now and why not.", object(json!({}), &[]), true, false),
        tool("command_run", "Run a command", "Runs one command by id with its arguments, as its button or key does. Exports wait until the file is written, report progress and can be cancelled; they replace a file that is already there only with `replace: true`.", object(json!({"id": prop("string", "The command's id, as command_list gives it (\"split.here\")."), "args": prop("object", "Its arguments, as command_list describes them.")}), &["id"]), false, true),
        tool(
            "command_batch",
            "Run commands in order",
            "Runs several commands in order, each as command_run does; stops at the first that fails unless `stop_on_error` is false.",
            object(
                json!({
                    "commands": {"type": "array", "description": "The commands: [{\"id\": \"split.here\", \"args\": {\"at\": 12.5}}, …].", "items": object(json!({"id": prop("string", "The command's id."), "args": prop("object", "Its arguments.")}), &["id"])},
                    "stop_on_error": prop("boolean", "Stop at the first failure (true unless given)."),
                }),
                &["commands"],
            ),
            false,
            true,
        ),
        tool("doc_inspect", "What is open", "The open videos (split points, parts and Keep or Skip, the files Export writes), the join (its parts, length, frame rate, what does not match), the mode, the playhead and the export.", object(json!({}), &[]), true, false),
        tool("video_inspect", "A video's facts", "Picture size, frame rate, frame and keyframe counts, length, codecs and sound of an open video, or of a file without opening it.", object(json!({"video": prop("integer", "An open video's number (V2 is 2); the one shown when neither is given."), "path": prop("string", "Absolute path of a file to look at without opening it.")}), &[]), true, false),
        tool(
            "frames_list",
            "List frames",
            "The frames (or only the keyframes) of an open video between two times, each with its number from 1, its time and whether it is a keyframe; at most 600 a call.",
            object(
                json!({
                    "video": prop("integer", "The video's number; the one shown when left out."),
                    "from": time("From: seconds, \"1:11.767\" or \"frame 4307\"; the start when left out."),
                    "to": time("To, the same way; the end when left out."),
                    "keyframes": prop("boolean", "Only keyframes."),
                }),
                &[],
            ),
            true,
            false,
        ),
        tool(
            "render_frame",
            "See a frame",
            "The picture of the frame shown at a time, as an image: of an open video, or of the joined video. 640 pixels wide unless asked, at most 1280.",
            object(
                json!({
                    "video": prop("integer", "An open video's number; the one shown when left out."),
                    "joined": prop("boolean", "A frame of the joined video (the default in Join mode)."),
                    "at": time("Where: seconds, \"1:11.767\" or \"frame 4307\"; the playhead when left out."),
                    "width": prop("integer", "Width in pixels, 16 to 1280."),
                }),
                &[],
            ),
            true,
            false,
        ),
    ];
    if window {
        list.extend([
            tool("ui_inspect", "What the window shows", "The window's mode, tabs, playhead, whether it plays, the caution tape's words, an open dialog, the export and its size.", object(json!({}), &[]), true, false),
            tool("ui_elements", "The window's controls", "The controls on screen now: stable id (\"split.here\", \"tabs.V2\", \"join.rate.highest\", \"tape.hide\"), name, place [x, y, width, height] in points and whether enabled.", object(json!({"prefix": prop("string", "Only ids that start with this.")}), &[]), true, false),
            tool(
                "ui_click",
                "Click in the window",
                "Clicks a control by id (or a point), as the mouse does; the owner sees it happen.",
                object(
                    json!({
                        "id": prop("string", "The control's id, as ui_elements gives it."),
                        "x": prop("number", "Or a point: x in points."),
                        "y": prop("number", "y in points."),
                        "button": {"type": "string", "enum": ["left", "right"], "description": "left unless given."},
                        "count": prop("integer", "2 for a double click."),
                    }),
                    &[],
                ),
                false,
                false,
            ),
            tool("ui_drag", "Drag in the window", "Presses at one control or point, moves to another and lets go (a part along the join, the playhead along a timeline).", object(json!({"from": {"anyOf": [{"type": "string"}, {"type": "array"}], "description": "A control's id or [x, y]."}, "to": {"anyOf": [{"type": "string"}, {"type": "array"}], "description": "A control's id or [x, y]."}}), &["from", "to"]), false, false),
            tool("ui_key", "Press a key", "Presses a key or shortcut in the window, as the Keys dialog names them: \"Space\", \"S\", \"K\", \"J\", \"Left\", \"Shift+Right\", \"Ctrl+O\", \"Delete\", \"Esc\".", object(json!({"key": prop("string", "The key.")}), &["key"]), false, false),
            tool("ui_type", "Type text", "Types text into the field that has the keyboard (the time field).", object(json!({"text": prop("string", "The text.")}), &["text"]), false, false),
            tool("ui_screenshot", "See the window", "The window, or one control of it, as an image.", object(json!({"id": prop("string", "Only this control."), "max_side": prop("integer", "Longest side in pixels, 1280 unless given.")}), &[]), true, false),
        ]);
    }
    list
}
