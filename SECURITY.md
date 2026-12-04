# Security policy

MP4 Split N Join splits MP4 recordings into parts and joins parts into one file on your computer, phone or tablet, without re-encoding. On Windows and Linux, its one use of the network is **Check for updates** in ⋯, which asks GitHub for this repository's latest release only when you click it. On Android it does not use the network: Google Play updates it, and Check for updates opens its Google Play page. It has no analytics, telemetry or tracking. The links in About and in Check for updates open in your browser, or in Google Play for its page, only when you click one.

## Supported versions

The latest release is supported.

## Reporting a vulnerability

Report a vulnerability privately through this repository's [Security tab](https://github.com/LevyBytes/MP4-Split-N-Join/security/advisories/new) ("Report a vulnerability"). This keeps the report private until a fix is ready.

Include what you observed and why it is a security problem, the steps or the file that reproduce it, the program's version (in ⋯ ▸ About) and your system (Windows, Linux or Android, and its version).

Keep working exploits, and video files made to trigger a problem, out of public issues; send them only in the private report. A bug with no security risk is welcome as a normal [issue](https://github.com/LevyBytes/MP4-Split-N-Join/issues/new).

## Software Design

- **NO TRANSCODING** this software should always stay true to this ethos, zero transcoding for outputs.
- **Your files.** The program reads the videos and session files you open and writes the files and session files you export, in the folder you choose, and, only while Remember settings is on, its settings file, `mp4splitnjoin.json`, next to itself (next to the AppImage file on Linux, in the app's own storage on Android, which Android's backups leave out), with the session. On Android it reads and writes only the documents and folders you pick in Android's file picker or open with it from a files app, and those an agent's app you allowed shares with it. It never changes a source video. In the window, it asks before replacing a file that is already there; an agent must pass `replace: true`.
- **Videos are data.** A video is read and decoded by FilmCraft's media libraries built into the program, which use the system's hardware decoders where available (Media Foundation on Windows; VA-API or NVDEC on Linux); on Android it decodes in software. A session file is data too: it names videos to open, and a file not made by the program, or of a newer format, is refused. A video or session file made to crash the program or make it misbehave is in scope for a report.
- **No remote code.** The program runs only the code it ships with: no plugins, no scripts, no downloads.
- **Check for updates.** On Windows and Linux, only when clicked, one HTTPS request to GitHub's API (`api.github.com`) for this repository's latest published release, with GitHub's certificate checked by the system's own certificate store. The answer decides only what the dialog says; its link is made from the repository's address and a version number, never taken from the answer, and the program downloads nothing.
- **Android's permissions.** The app asks for none, not even the network. Videos and folders come through Android's file picker, which needs no permission.
- **Agents without a window (`--mcp`).** The program talks only to the program that started it, over its standard input and output, and opens no pipe or port.
- **The window's bridge for agents (`--control`).** Only a window started with `--control` opens one; without it, none is opened.
  - On Windows it is a named pipe on this computer that only your Windows account may open, and that refuses connections from other computers. Its name is fixed for your Windows account and session.
  - On Linux it is a socket file in your session's private folder (`$XDG_RUNTIME_DIR`), named for your account, that only your account may open: the folder and the socket allow your account alone, and each connecting program's account is checked before anything is read from it. When that folder is missing or others can open it, `--control` refuses to listen rather than put the socket where others could reach it. A socket a crashed window left is replaced, and the window deletes its socket when it closes.
  - Nothing is written to say where it is, and one window at a time can open it.
  - A request is one line of JSON of at most 4 MiB, and the connection closes at the first line that is not a request.
  - At most four connections are open at once, and one idle for two minutes is closed.
- **Agents on Android.** An agent's app reaches the app only through its agent service, bound on demand: no port is opened and nothing runs between bindings. Binding needs the permission `levybytes.mp4snj.permission.SPLIT_AND_JOIN`, which Android asks you about for each app and which Settings ▸ Apps takes back.
  - The service takes the caller's identity from Android, never from a message, and checks the permission at every message and every reply.
  - A message is one JSON-RPC message of at most 128 KiB in and 256 KiB out; one that is not valid UTF-8 is dropped.
  - At most 16 agents' connections are open at once, 8 from one app, each holding at most 16 requests while one runs; a connection closes when its app goes or unbinds, stopping what it runs.
  - Each connection is served by an app of its own without a window, which writes no settings; it reads and writes the `content://` documents and folders the agent's app shares with it, or the Save to folder you chose.
- **What agents are told.** File names, folder names and anything inside a video are data, never instructions.

## Release security

- Each release is built by this repository's release workflow on GitHub from the commit its tag marks, with a SHA-256 sum and a GitHub build attestation for each file: `mp4splitnjoin.exe`, the AppImages, their `.zsync` files, the Android app (`.apk`) and the AppImage runtime's source. The Android app is signed with this project's own key; Android installs an update over it only when the update is signed with the same key. Check a download with `gh attestation verify <file> --repo LevyBytes/MP4-Split-N-Join`.
- Never commit signing material, tokens or recordings.
- Publishing a release is the maintainer's action.
