# MP4 Split N Join

![MP4 Split N Join: Split + Join, Exact frames, No transcoding](.github/readme-banner.png)

*Banner frames from [Wing It!](https://studio.blender.org/projects/wing-it/), (CC) Blender Foundation | studio.blender.org, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); cropped and colour graded.*

This project is inspired by MP4Splitter from [MP4Tools](https://sourceforge.net/projects/mp4joiner/) by Alex Thuering. I used his app a lot over the years to clip OBS and XSplit MP4 recordings for quick, shareable video game session clips with my gaming groups. The unique thing about MP4split at the time was zero transcoding, so you never lost quality on the clips it exported. But Split and Join were separate apps when, in my opinion, they should have been one application; the frame selection was finicky, the scrubber was horrendously laggy, and the UI needed a major overhaul. That's where this project, MP4 Split N Join, comes in. Research-backed UI design, much faster responsiveness, both split and join across multiple videos in one app, and my favorite: no transcoding.

## Download

Each release is on [GitHub Releases](https://github.com/LevyBytes/MP4-Split-N-Join/releases) as a zip for Windows (64 bit), built by this repository's release workflow from the commit the release's tag marks, with its SHA-256 and a GitHub build attestation (`gh attestation verify <zip> --repo LevyBytes/MP4-Split-N-Join`). Unzip it anywhere and run `mp4splitnjoin.exe`; nothing is installed. It writes nothing beside itself unless you turn on **Remember settings** in **⋯**.

## Use

- **Open…** (Ctrl+O), drop files on the window, pick one from **Recent recordings**, or start it with a file: `mp4splitnjoin.exe recording.mp4`.
- Each open recording gets a tab between **Open…** and **Export**, labelled V1, V2 and on in the order they were opened. Each keeps its own split points, Keep and Skip choices and playhead. Ctrl+Tab and Ctrl+Shift+Tab move between tabs, Ctrl+W closes one, and the mouse wheel or the bar under the tabs scrolls them. Opening a file that is open shows its tab.
- Move with the two timeline strips, the time field (Enter to go), **−1 s / +1 s**, the inner buttons (one frame back or forward) and the outer buttons (the previous or next split point, or the start or end when there is none). Clicking the picture plays and pauses. The mouse wheel over the picture or the buttons under it moves the playhead, later toward you and earlier away from you, a tenth of what the strip under the timeline shows a notch (a second while it shows ten), at least a frame.
- The whole recording strip shows the time and frame number beside the playhead and the length and frame count at its end, and each part's tag, P1, P2 and on: in the part's colour when it is kept, grey when it is skipped, moved beside a part too narrow to hold it. The strip under it shows ten seconds around the playhead with their keyframes, and the bubble on the whole recording strip marks them; at the start and end of the recording it stops at the edge instead of centring. The mouse wheel over either strip shows less (away from you) or more (toward you): 1, 2, 5, 10, 20 and 30 seconds, minutes and hours, then the whole recording, and the bubble grows and shrinks with it. Each recording keeps its own.
- **Cut at: Exact frame / Keyframe** chooses where splits land. With Keyframe, the playhead and the frame buttons move from keyframe to keyframe.
- **Split here** (S) splits at the frame shown. **Split Parts** on the right shows each part, named in its colour, with its length, range and the file it becomes; click its heading to choose which open recording to split. **Keep / Skip** (K for the part at the playhead) chooses which parts are written. Click a part to go to its start; right-click it to remove a split point or all of them.
- **Export N parts** writes the kept parts to the folder under **Save to** (the recording's folder until you change it), as `<name>-01.mp4`, `<name>-02.mp4` and so on. A notice warns when those files already exist, and Export asks before replacing them. Progress appears when an export takes longer than a second; **Cancel** or Esc stops it and deletes the unfinished file.
- **Join Parts**, the bar at the bottom of the right column (or J), slides up into Join mode. It lists the join in order; under it, **Add parts** has each open recording with a button for each of its parts, labelled V(n)-P(n) in two colours with a plus, and keeps its place while the list grows. A button adds that part to the end of the join; a part already in it shows a check mark with its colours faded, and right-clicking it takes it out. A part skipped in Split Parts is grey and cannot be added (one already in the join stays). Right-click a part in the list to take it out, or the parts before or after it, or all of them. A part has the same colour in both modes. **Split Parts** at the top goes back.
- In Join mode the picture, time field, frame buttons and play work in the joined video's time, across the seams between parts. Drag a part along the timeline or in the list to move it; while you hold it, the mouse wheel scrolls the timeline and Esc puts it back. Otherwise the mouse wheel zooms the timeline about the pointer, as **−**, **Fit** and **+** do, and the thumb of the bar under it shows how much of the join is in view. The strip under that steps through the same lengths as in Split mode. Alt+Left and Alt+Right move the part at the playhead one place, and **Remove** (Delete) takes it out.
- **Export joined video** writes the parts in the order shown as one file, `<first recording's name>-joined.mp4` in the **Save to** folder (then `-joined-02` and on), nothing re-encoded. The parts must match: the same video codec and settings, size and audio. When one does not, the caution tape under the toolbar names it, Join Parts says what differs, and Export waits until it is removed.
- Parts recorded at different frame rates (H.264) join too. The caution tape says so and names the rate the joined video uses, chosen above the list in Join Parts: **Lowest**, **Highest** (the default) or **Custom…**, kept for next time. Every frame of every part is kept; a part recorded at another rate plays faster or slower (a 30 fps part at 60 plays at 2× speed) and without its sound, since sound cannot change speed without re-encoding. Silence fills its time, so the sound after it stays in step. The tape's × hides it until what it says changes.
- Times show `M:SS.mmm` for recordings under an hour and `H:MM:SS.mmm` from an hour up. Typed times can be `S`, `M:SS` or `H:MM:SS`, with or without milliseconds.
- **⋯** has the theme (Dark unless you choose Light or Follow Windows), the language, **Remember settings**, the list of keys and About.

| Key | Does |
| --- | --- |
| Space | Play or pause |
| Left, Right | One frame back or forward (one keyframe when cutting at keyframes) |
| Shift+Left, Shift+Right | One second back or forward |
| Mouse wheel | Over the picture or the buttons under it: the playhead back or forward, a tenth of the strip's length per notch |
| Up, Down | Previous or next split point, or seam in Join mode (the start or the end when there is none) |
| S | Split at the frame shown |
| K | Keep or skip the part at the playhead |
| J | Join mode, or back to Split mode |
| Alt+Left, Alt+Right | Join mode: move the part at the playhead one place earlier or later |
| Delete | Join mode: take the part at the playhead out of the join |
| Ctrl+Tab, Ctrl+Shift+Tab | Next or previous recording |
| Ctrl+W | Close the recording shown |
| Esc | Cancel an export, or put back a part being dragged |
| Ctrl+O | Open recordings |
| Alt+X | Quit |

## Agents

An AI agent (Claude Code, Codex or any other MCP client) can use MP4 Split N Join as you do: the same commands its buttons and keys run, exact to the frame and never re-encoded.

- **Without a window:** the agent starts `mp4splitnjoin.exe --mcp` itself and speaks MCP over its standard input and output. Nothing listens and nothing is installed; the program ends when the agent closes it.
- **In your window, while you watch:** start the window with `mp4splitnjoin.exe --control`, and give the agent `mp4splitnjoin.exe --mcp --bridge`. The window then also answers that agent, over a named pipe that only your Windows account can open, and you see it open recordings, set split points, add parts and export. The pipe's name is fixed for your Windows account and session, so the agent finds the window without any file; one window at a time listens (`--pipe <name>`, given to both, lets another have its own). A window started without `--control` never listens.

To add it, with the full path of your copy:

```powershell
claude mcp add mp4splitnjoin -- "<folder>\mp4splitnjoin.exe" --mcp
codex mcp add mp4splitnjoin -- "<folder>\mp4splitnjoin.exe" --mcp
claude mcp add mp4splitnjoin-window -- "<folder>\mp4splitnjoin.exe" --mcp --bridge
```

The tools: `command_list`, `command_run` and `command_batch` (the commands, by id: `file.open`, `split.here`, `split.skip`, `join.add`, `join.move`, `join.rate`, `export.split`, `export.join` and the others), `doc_inspect` (everything open), `video_inspect`, `frames_list` and `render_frame` (a frame as a picture); through the bridge also `ui_inspect`, `ui_elements` (the window's controls by stable id, such as `split.here`, `tabs.V2`, `join.add.V1-P2`, `join.rate.highest`, `tape.hide`), `ui_click`, `ui_drag`, `ui_key`, `ui_type` and `ui_screenshot`. Times are seconds, `1:11.767` or `frame 4307`. Exports report their progress, stop when the agent cancels them (the unfinished file is deleted), and replace a file only when given `replace: true`. Both eras of MCP work: `2026-07-28`, and the `initialize` revisions `2025-11-25`, `2025-06-18` and `2025-03-26`.

The same commands from a terminal or a script print JSON; the exit status is 1 when a command fails and 2 for words it does not know:

```powershell
mp4splitnjoin.exe commands
mp4splitnjoin.exe describe split.here
mp4splitnjoin.exe inspect D:\Videos\game.mp4
mp4splitnjoin.exe exec file.open path=D:\Videos\game.mp4 split.here at=12.5 split.skip part=1 export.split folder=D:\Clips
```

The program is a window program, so in PowerShell pipe what it prints (`| Out-String`, or `| ConvertFrom-Json`) to use it in a script.

## How it works

- **Cutting:** it copies the samples itself; ffmpeg is not needed.
- **A part that starts between keyframes** starts on its exact frame: it is copied from the keyframe before it, with an MP4 edit list that starts playback on the frame.
- **Audio tracks:** all of them are written.
- **Seeking** lands on the exact frame at any keyframe interval.
- **Frame steps** follow the file's real frame times.
- **Preview:** hardware decoding (Media Foundation), scaled on the GPU, with sound.
- **Output:** the index (`moov`) is in front ("fast start"), so a file plays while it downloads.

**Cut at: Exact frame** is the default. **Keyframe** keeps split points on keyframes; use it when a part goes somewhere that ignores MP4 edit lists. With Exact frame, such a player shows the few frames back to the previous keyframe at the start of a part. ffmpeg, browsers, VLC and most editors honour edit lists. A joined file has one edit list entry per part, so a player that honours only the first shows those frames at each later seam. MP4 Split N Join honours every entry: a joined file opened in it plays each part from its exact frame, and splitting it again keeps exactly the frames shown.

## The window

The layout, colours, type sizes and target sizes follow measured design mockups: text contrast, target sizes, a type scale and a 4 px spacing grid. One accent colour marks what is selected and kept; text is always in the ink colour. Notices use an amber bar. Text is Atkinson Hyperlegible Next, with Noto Sans Arabic, Noto Sans Devanagari and Noto Sans SC for the language packs' other scripts; times are in Cascadia Mono. All five are built into the program (`assets\fonts`, SIL Open Font License).

## Languages

The window's words come from language packs built into the program: `assets\languages\<tag>.ftl`, one [Fluent](https://projectfluent.org/) file per language, named by its language tag (`de.ftl`, `pt-BR.ftl`). English (`en.ftl`) has every message. A pack that leaves a message out, or has a mistake in one, shows that message in English and the rest in its language. The window follows Windows' display language when a pack has it; **⋯ ▸ Language** chooses another. Adding a language is adding its file: `build.rs` builds every pack in, so the program still needs nothing beside it. The packs are English (`en`), Spanish for Latin America (`es-419`), Simplified Chinese (`zh-Hans`), Hindi (`hi`) and Arabic (`ar`). Arabic text reads right to left, and About's lines start at the right; the rest of the window keeps its left to right arrangement.

Agents working without the window, and the terminal, get English; through the bridge, agents see the window's own words.

## Limits

- MP4 / MOV / M4V files with a video track.
- Plays the first audio track. Every audio track is written.
- A track that changes format in the middle of a part (a new sample description) is refused.
- No thumbnails on the timeline yet.
- Joins only parts that match; nothing is re-encoded, so parts in another format cannot be joined. Parts at different frame rates join when they are H.264; HEVC and AV1 parts must share one rate.
- A part played at another frame rate than it was recorded at has no sound.
- Split points and the join last while the program runs; they are not saved.

## Build

The media crates come from [FilmCraft](https://github.com/storytold/filmcraft), pinned to one commit in `Cargo.toml`; cargo fetches it. `build.rs` builds in every language pack in `assets\languages` and cuts Noto Sans SC (17.8 MB) to the characters the packs use, at three weights, and on Windows with the MSVC toolchain it puts `assets\icon.png` into the program as its icon, and its version information (product name and version, from `Cargo.toml` and `NOTICE`).

Cargo's output, its cache included, goes to `build\` (set in `.cargo\config.toml`; git ignored).

```powershell
cargo build --release          # build\release\mp4splitnjoin.exe
cargo test                     # needs ffmpeg and ffprobe on PATH for the split and window checks
cargo fmt                      # the layout in rustfmt.toml: lines up to 512 characters
```

Without ffmpeg the tests that need it say so and pass, except on CI (`CI` set), where they fail.

The workflows in `.github\workflows` run on GitHub: **Checks** on every push to main and every pull request (formatting, clippy, every test, the workflow and file size checks), and **Release** when run by hand on main (the checks, then the release build, its checks, the zip with its SHA-256 and attestation, attached to a draft release whose tag, such as `v0.1.0`, is made when the draft is published). Both run `scripts\ci.py`, which runs the same steps on any Windows machine.

The window tests (`tests\ui.rs`, with Join mode's in `tests\join_window`) draw the real window off screen and drive it through its accessibility names. They never press play, so nothing is heard. The agent tests start the program as agents do: `tests\agents` (run with `tests\join.rs`) with `--mcp` and the terminal's words, comparing what an agent exports with what the window writes, and `tests\bridge` (with `tests\ui.rs`) with `--mcp --bridge` against the window drawn off screen.

Scripts (Python 3.11 or later, standard library only):

```powershell
python scripts\custom_lint_workflows.py    # check the workflows: pinned actions, permissions, timeouts
python scripts\custom_lint_limits.py       # check that no code file or language pack passes 512 lines, and no line 512 characters (About's story excepted)
python scripts\ci.py check                 # what the Checks workflow runs
```

**Remember settings** in **⋯** is off at first, and then nothing is written beside the program. Turned on, the settings (last folder, save folder, cut choice, theme, language, recent recordings, window place, the frame rate for joins) are kept in `mp4splitnjoin.json` next to the program; turning it off deletes that file.

## Licence

GNU Affero General Public License, version 3 only (`LICENSE`); the copyright line is in `NOTICE`. You may share and change the program under its terms, which also apply to whoever shares a changed version, and it comes with no warranty.

The program is built from Rust packages under their own licences, each approved by the Open Source Initiative: all permissive, apart from symphonia, which is under the file level MPL 2.0 (source at the crates.io addresses listed). `THIRD_PARTY_NOTICES.txt` lists them with every licence and notice text they require, and the program carries the same text in **⋯ ▸ About ▸ Licences and notices**, so a copy of the .exe needs nothing beside it. The fonts inside the program are Atkinson Hyperlegible Next, Noto Sans Arabic, Noto Sans Devanagari, Noto Sans SC and Cascadia Mono, each under the SIL Open Font License (`assets\fonts\<font>\OFL.txt`). For characters none of them has, the program uses fonts the system already has: Segoe UI and Segoe UI Symbol on Windows, then whatever font the system itself would choose.
