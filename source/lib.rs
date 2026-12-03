//! MP4 Split N Join: split MP4 recordings into parts and join parts of them, without re-encoding.
//!
//! It copies the samples itself with the MP4 demuxer and muxer from craft-libs (through
//! FilmCraft's `filmcraft-isobmff`).
//!
//! - [`app`]: the window; `split_view` and `join_view` draw its Split and Join modes.
//! - [`video`]: one open video, its split points and its parts.
//! - [`join`]: the join, and whether its parts can be joined without re-encoding.
//! - [`colours`]: the V(n) and P(n) label colours.
//! - [`look`]: the window's colours, type, icons and painted controls; `tape` draws the caution
//!   tape under the toolbar.
//! - [`language`]: the window's text, from the language packs built into the program.
//! - [`player`] and [`audio`]: showing frames and playing sound.
//! - [`settings`]: what is remembered between runs; [`session`]: the editing session kept with
//!   them and in session files.
//! - [`updates`]: whether GitHub has a newer release.
//! - [`timefmt`]: the `M:SS.mmm` and `H:MM:SS.mmm` time text shown and accepted.
//! - [`timeline`]: where every video frame and keyframe of a file sits on the player's timeline.
//! - [`edits`]: reading files with an edit list entry per part, as joined videos are.
//! - [`h264`]: the level and timing of H.264 headers, for joining recordings at different rates.
//! - [`split`]: writing the parts, and the joined video; [`files`]: the file access they and the
//!   window go through.
//! - [`commands`]: every command the buttons, keys and agents run, by a stable id.
//! - [`control`]: what agents ask the app, without a window or through it; [`pipe`] is the
//!   bridge to a window started with `--control`.
//! - [`mcp`]: the MCP server (`--mcp`); [`cli`]: the terminal words (`commands`, `exec`).
//! - `android` (on Android): the app's start there, and what its Java activity does for it.

#[cfg(target_os = "android")]
pub mod android;
pub mod app;
pub mod audio;
pub mod cli;
pub mod colours;
pub mod commands;
pub mod control;
pub mod edits;
pub mod files;
pub mod h264;
pub mod join;
mod join_view;
pub mod language;
pub mod look;
pub mod mcp;
pub mod pipe;
pub mod player;
pub mod session;
pub mod settings;
pub mod split;
mod split_view;
mod tape;
pub mod timefmt;
pub mod timeline;
pub mod updates;
pub mod video;
