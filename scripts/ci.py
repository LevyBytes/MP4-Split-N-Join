#!/usr/bin/env python3
"""The steps the GitHub workflows run (.github/workflows/checks.yml and release.yml), kept here so
they run the same way, and can be checked, on a developer's machine.

Usage:
    python scripts/ci.py ffmpeg FOLDER     download the pinned ffmpeg build for this system, check
                                           its SHA-256, unpack ffmpeg and ffprobe into FOLDER/bin
                                           and put that first on PATH (GitHub's too, for later
                                           steps)
    python scripts/ci.py rust              the toolchain RUSTUP_TOOLCHAIN names, with clippy and
                                           rustfmt (and rustup, on a Linux runner without it)
    python scripts/ci.py check             formatting, clippy, every test, the workflow and file
                                           size checks
    python scripts/ci.py package FOLDER    Windows: the release build, its version resource, the
                                           program as agents use it and the licence texts built
                                           into it, then mp4splitnjoin.exe in FOLDER
    python scripts/ci.py draft FOLDER      the release's files in FOLDER, each checked there:
                                           SHA256SUMS.txt for them and RELEASE_NOTES.md

Linux's AppImage is made by scripts/ci_appimage.py, Android's app by scripts/ci_android.py.
Standard library only. Each command is printed before it runs, with its output; the first failure
stops with exit status 1. In a workflow step (GITHUB_OUTPUT set), draft also gives the release's
tag, v<the version in Cargo.toml>, as the step's output `tag`.
"""

from __future__ import annotations

import hashlib
import json
import os
import platform
import queue
import shutil
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import tomllib
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PRODUCT = "MP4 Split N Join"
# ffmpeg for the tests and the release check: the essentials build of 8.1.1 from gyan.dev, the
# version the tests are run with locally. The SHA-256 is the one GitHub lists for the file.
FFMPEG_URL = "https://github.com/GyanD/codexffmpeg/releases/download/8.1.1/ffmpeg-8.1.1-essentials_build.zip"
FFMPEG_SHA256 = "6f58ce889f59c311410f7d2b18895b33c03456463486f3b1ebc93d97a0f54541"
# On Linux: BtbN's build of ffmpeg's 8.1 branch from 2026-11-30, the last of that month, which BtbN
# keeps; for each processor, with the SHA-256 GitHub lists for the file.
BTBN = "https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-n8.1.3-1018-g945159fc5b"
FFMPEG_LINUX = {
    "x86_64": (f"{BTBN}-linux64-gpl-8.1.tar.xz", "3bd3f0fbc19de29dc1ab395ca8539cd4f202d6a95be6a7ff7a8e2ddb966f92da"),
    "aarch64": (f"{BTBN}-linuxarm64-gpl-8.1.tar.xz", "ecc3b94e08441bbb1d1ed4e1d27c6000d8f8e7069a74661db639b8228fce6fdd"),
}
# The release's Linux processors, as AppImage names them
ARCHES = ("x86_64", "aarch64")
NO_WINDOW = 0x08000000 if os.name == "nt" else 0


class Failed(Exception):
    pass


def run(cmd: list[str | Path], cwd: Path = ROOT) -> None:
    """Run a command with its output shown as it comes; fail on a nonzero exit status."""
    shown = " ".join(str(c) for c in cmd)
    print(f"\n> {shown}", flush=True)
    started = time.monotonic()
    proc = subprocess.Popen([str(c) for c in cmd], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, creationflags=NO_WINDOW)
    assert proc.stdout is not None
    for raw in proc.stdout:
        sys.stdout.write(raw.decode("utf-8", errors="replace"))
        sys.stdout.flush()
    code = proc.wait()
    print(f"< exit {code} after {time.monotonic() - started:.0f} s: {shown}", flush=True)
    if code != 0:
        raise Failed(f"{shown} exited with {code}")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def python(script: str) -> list[str | Path]:
    return [sys.executable, "-X", "utf8", "-I", "-B", ROOT / "scripts" / script]


# ---- ffmpeg ------------------------------------------------------------------------------------


def download(url: str, digest: str, path: Path) -> None:
    """`url` into `path` (kept when it is there with the pinned SHA-256 already), checked by it."""
    if not path.is_file() or sha256(path) != digest:
        for attempt in range(1, 4):
            print(f"Downloading {url} (attempt {attempt})", flush=True)
            try:
                with urllib.request.urlopen(url, timeout=120) as response, path.open("wb") as out:
                    while block := response.read(1 << 20):
                        out.write(block)
                break
            except OSError as e:
                print(f"download failed: {e}", flush=True)
                if attempt == 3:
                    raise Failed(f"{path.name} could not be downloaded") from e
                time.sleep(10 * attempt)
    got = sha256(path)
    if got != digest:
        raise Failed(f"{path.name} has SHA-256 {got}, not the pinned {digest}")
    print(f"{path.name} SHA-256 {got}: as pinned")


def ffmpeg(folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    bin_dir = folder / "bin"
    bin_dir.mkdir(exist_ok=True)
    if os.name == "nt":
        archive = folder / "ffmpeg.zip"
        download(FFMPEG_URL, FFMPEG_SHA256, archive)
        with zipfile.ZipFile(archive) as z:
            for wanted in ("ffmpeg.exe", "ffprobe.exe"):
                names = [n for n in z.namelist() if n.endswith(f"/bin/{wanted}")]
                if len(names) != 1:
                    raise Failed(f"ffmpeg.zip holds {len(names)} copies of bin/{wanted}")
                # written under its own name only, whatever the path inside the archive
                (bin_dir / wanted).write_bytes(z.read(names[0]))
        program = bin_dir / "ffmpeg.exe"
    else:
        machine = platform.machine()
        if machine not in FFMPEG_LINUX:
            raise Failed(f"no pinned ffmpeg for {machine}")
        url, digest = FFMPEG_LINUX[machine]
        archive = folder / "ffmpeg.tar.xz"
        download(url, digest, archive)
        with tarfile.open(archive, "r:xz") as t:
            for wanted in ("ffmpeg", "ffprobe"):
                members = [m for m in t.getmembers() if m.isfile() and m.name.endswith(f"/bin/{wanted}")]
                if len(members) != 1:
                    raise Failed(f"ffmpeg.tar.xz holds {len(members)} copies of bin/{wanted}")
                source = t.extractfile(members[0])
                assert source is not None
                # written under its own name only, whatever the path inside the archive
                (bin_dir / wanted).write_bytes(source.read())
                (bin_dir / wanted).chmod(0o755)
        program = bin_dir / "ffmpeg"
    add_to_path(bin_dir)
    run([program, "-hide_banner", "-version"])


def add_to_path(folder: Path) -> None:
    """`folder` first on PATH, for this script and, in a workflow, for the steps after it."""
    os.environ["PATH"] = f"{folder}{os.pathsep}{os.environ.get('PATH', '')}"
    if github_path := os.environ.get("GITHUB_PATH"):
        with open(github_path, "a", encoding="utf-8") as f:
            f.write(f"{folder}\n")


# ---- rust --------------------------------------------------------------------------------------

RUSTUP_INIT = "https://static.rust-lang.org/rustup/dist/{}/rustup-init"


def rust() -> None:
    """The toolchain RUSTUP_TOOLCHAIN names, with clippy and rustfmt; rustup first on a Linux
    runner that has none, its installer checked by the SHA-256 published beside it."""
    toolchain = os.environ.get("RUSTUP_TOOLCHAIN")
    if not toolchain:
        raise Failed("RUSTUP_TOOLCHAIN names no toolchain")
    rustup = shutil.which("rustup")
    if rustup is None:
        triples = {"x86_64": "x86_64-unknown-linux-gnu", "aarch64": "aarch64-unknown-linux-gnu"}
        if os.name == "nt" or platform.machine() not in triples:
            raise Failed("rustup is not on PATH")
        url = RUSTUP_INIT.format(triples[platform.machine()])
        with urllib.request.urlopen(f"{url}.sha256", timeout=60) as response:
            digest = response.read().decode().split()[0]
        with tempfile.TemporaryDirectory(prefix="rustup-") as scratch:
            init = Path(scratch) / "rustup-init"
            download(url, digest, init)
            init.chmod(0o755)
            run([init, "-y", "--no-modify-path", "--profile", "minimal", "--default-toolchain", "none"])
        add_to_path(Path.home() / ".cargo" / "bin")
        rustup = str(Path.home() / ".cargo" / "bin" / "rustup")
    run([rustup, "toolchain", "install", toolchain, "--profile", "minimal", "--component", "clippy,rustfmt", "--no-self-update"])


# ---- check -------------------------------------------------------------------------------------


def private_runtime_folder() -> None:
    """On Linux the bridge's socket goes only in $XDG_RUNTIME_DIR when this account alone can open
    it, as a desktop session's is. Where it is not (a CI runner, WSL's shared folder), the tests
    get a folder of their own like it."""
    current = os.environ.get("XDG_RUNTIME_DIR", "")
    try:
        st = os.stat(current) if current else None
    except OSError:
        st = None
    if st and stat.S_ISDIR(st.st_mode) and st.st_uid == os.getuid() and st.st_mode & 0o077 == 0:
        return
    folder = tempfile.mkdtemp(prefix="xdg-runtime-")  # made for this account alone (0700)
    os.environ["XDG_RUNTIME_DIR"] = folder
    print(f"XDG_RUNTIME_DIR ({current or 'not set'}) is not this account's alone: the tests use {folder}", flush=True)


def check() -> None:
    if os.name != "nt":
        private_runtime_folder()
    run(["cargo", "fmt", "--all", "--check"])
    run(["cargo", "clippy", "--all-targets", "--locked", "--", "-D", "warnings"])
    run(["cargo", "test", "--locked"])
    run(python("custom_lint_workflows.py"))
    run(python("custom_lint_limits.py"))


# ---- package -----------------------------------------------------------------------------------


def manifest() -> tuple[str, str]:
    """The version in Cargo.toml, and the repository as `owner/name`."""
    package = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    return package["version"], package["repository"].removeprefix("https://github.com/")


def package(out: Path) -> None:
    if os.name != "nt":
        raise Failed("package makes the Windows program; scripts/ci_appimage.py package makes the AppImage")
    version, _ = manifest()
    run(["cargo", "build", "--release", "--locked"])
    meta = subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT, capture_output=True, check=True, creationflags=NO_WINDOW)
    exe = Path(json.loads(meta.stdout)["target_directory"]) / "release" / "mp4splitnjoin.exe"
    check_version_resource(exe, version)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mp4splitnjoin-release-check-") as scratch:
        check_as_agents_use_it(exe, Path(scratch))
    # the release is the program alone: it shows NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt in
    # About, Licences and notices, so it carries each of them whole
    asset = out / "mp4splitnjoin.exe"
    shutil.copyfile(exe, asset)
    built = asset.read_bytes()
    for name in ("NOTICE", "LICENSE", "THIRD_PARTY_NOTICES.txt"):
        if (ROOT / name).read_bytes() not in built:
            raise Failed(f"{asset.name} does not carry {name} whole")
    print(f"{asset.name} carries NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt whole")
    print(f"\n{asset} ({asset.stat().st_size:,} bytes), SHA-256 {sha256(asset)}")


# ---- draft -------------------------------------------------------------------------------------


def release_files(version: str) -> list[str]:
    """Every file of the release, in the order the notes name them."""
    images = [f"MP4-Split-N-Join-{version}-{arch}.AppImage" for arch in ARCHES]
    return ["mp4splitnjoin.exe", *images, f"MP4-Split-N-Join-{version}.apk", *(f"{i}.zsync" for i in images), "appimage-runtime-source.tar.xz"]


def draft(folder: Path) -> None:
    """The release's files, made by the Windows, Linux and Android jobs, all there and nothing else; then
    SHA256SUMS.txt for them and RELEASE_NOTES.md."""
    version, repository = manifest()
    wanted = release_files(version)
    present = sorted(p.name for p in folder.iterdir() if p.is_file() and p.name not in ("SHA256SUMS.txt", "RELEASE_NOTES.md"))
    if sorted(wanted) != present:
        raise Failed(f"the release's files are {present}, not {sorted(wanted)}")
    sums = "".join(f"{sha256(folder / name)}  {name}\n" for name in wanted)
    (folder / "SHA256SUMS.txt").write_text(sums, encoding="utf-8", newline="\n")
    (folder / "RELEASE_NOTES.md").write_text(release_notes(version, repository), encoding="utf-8", newline="\n")
    print(sums, flush=True)
    if github_output := os.environ.get("GITHUB_OUTPUT"):
        with open(github_output, "a", encoding="utf-8") as f:
            f.write(f"tag=v{version}\n")
        print(f"the release's tag: v{version}")


def release_notes(version: str, repository: str) -> str:
    image = f"MP4-Split-N-Join-{version}-x86_64.AppImage"
    return (
        f"{PRODUCT} {version} for Windows, Linux and Android.\n\n"
        "- **Windows** (64 bit): download `mp4splitnjoin.exe`, put it in a folder of its own and run it. It needs no installation and nothing beside it, as its licences are built in (⋯ ▸ About ▸ Licences and notices). This release is not code signed, so Windows SmartScreen may warn the first time it runs: choose More info, then Run anyway.\n"
        f"- **Linux** (64 bit PCs): download `{image}`, or `MP4-Split-N-Join-{version}-aarch64.AppImage` for ARM, mark it executable (`chmod +x {image}`, or in its file properties) and run it. It needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or a later release), a desktop with Vulkan or OpenGL drivers, ALSA sound and FUSE (most have them); without FUSE, start it with `--appimage-extract-and-run`.\n"
        f"- **Android** (8.0 or newer, on 64 bit ARM or x86-64): download `MP4-Split-N-Join-{version}.apk` on the phone or tablet and open it; the first time, Android asks to allow installing apps from the browser or file manager it was opened in. The app is shown in landscape. It opens videos through Android's file picker, or from a file manager's Open with, and saves the parts to a folder you pick.\n\n"
        "It writes nothing beside itself unless you turn on Remember settings in ⋯; then its settings and the session are kept in `mp4splitnjoin.json` next to it (next to the AppImage file on Linux, in the app's own storage on Android). On Windows and Linux, ⋯ ▸ Check for updates asks GitHub for the latest release when clicked; on Android, which Google Play updates, it opens the app's Google Play page.\n\n"
        f"To check a download, compare its SHA-256 with `SHA256SUMS.txt`, or run `gh attestation verify <file> --repo {repository}`, which shows it was built by this repository's release workflow from the commit the tag `v{version}` marks.\n\n"
        "`appimage-runtime-source.tar.xz` is the source of the AppImage runtime each AppImage file begins with, and of the libfuse it links in, as libfuse's licence asks. The `.zsync` files let AppImage managers, such as Gear Lever and AppImageUpdate, update an AppImage from this page.\n"
    )


def check_version_resource(exe: Path, version: str) -> None:
    """The version resource Windows reads: the product's name, and the version from Cargo.toml as
    text and as numbers, the same for the file and the product."""
    import ctypes
    from ctypes import wintypes

    lib = ctypes.WinDLL("version")
    lib.GetFileVersionInfoSizeW.argtypes = [wintypes.LPCWSTR, ctypes.POINTER(wintypes.DWORD)]
    lib.GetFileVersionInfoSizeW.restype = wintypes.DWORD
    lib.GetFileVersionInfoW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p]
    lib.GetFileVersionInfoW.restype = wintypes.BOOL
    lib.VerQueryValueW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR, ctypes.POINTER(ctypes.c_void_p), ctypes.POINTER(wintypes.UINT)]
    lib.VerQueryValueW.restype = wintypes.BOOL
    size = lib.GetFileVersionInfoSizeW(str(exe), None)
    if not size:
        raise Failed(f"{exe.name} has no version resource")
    data = ctypes.create_string_buffer(size)
    if not lib.GetFileVersionInfoW(str(exe), 0, size, data):
        raise Failed(f"{exe.name}: its version resource cannot be read")

    def value(path: str) -> tuple[int, int] | None:
        pointer, length = ctypes.c_void_p(), wintypes.UINT()
        if not lib.VerQueryValueW(data, path, ctypes.byref(pointer), ctypes.byref(length)) or not pointer.value:
            return None
        return pointer.value, length.value

    fixed = value("\\")
    if fixed is None or fixed[1] < 52:
        raise Failed(f"{exe.name}: no fixed version information")
    signature, _, file_high, file_low, product_high, product_low = struct.unpack("<6I", ctypes.string_at(fixed[0], 24))
    major, minor, patch = (int(p) for p in version.split("-")[0].split("+")[0].split("."))
    numbers = ((major << 16) | minor, patch << 16)
    translation = value("\\VarFileInfo\\Translation")
    if translation is None:
        raise Failed(f"{exe.name}: no translation in the version resource")
    lang, codepage = struct.unpack("<HH", ctypes.string_at(translation[0], 4))
    strings = {}
    for key in ("ProductName", "ProductVersion", "FileVersion", "FileDescription", "OriginalFilename"):
        found = value(f"\\StringFileInfo\\{lang:04X}{codepage:04X}\\{key}")
        strings[key] = ctypes.wstring_at(found[0], found[1]).rstrip("\0") if found else None
    print(f"version resource: {strings}, file {file_high:#x}.{file_low:#x}, product {product_high:#x}.{product_low:#x}")
    expected = {"ProductName": PRODUCT, "ProductVersion": version, "FileVersion": version, "FileDescription": PRODUCT, "OriginalFilename": "mp4splitnjoin.exe"}
    wrong = {k: (strings[k], v) for k, v in expected.items() if strings[k] != v}
    if signature != 0xFEEF04BD or (file_high, file_low) != numbers or (product_high, product_low) != numbers or wrong:
        raise Failed(f"{exe.name}: the version resource does not match {version}: {wrong or 'the numbers differ'}")


def check_as_agents_use_it(exe: Path, scratch: Path) -> None:
    """The release program as agents and scripts use it: --mcp over pipes, then the terminal words
    with their output captured, on a short recording made with ffmpeg."""
    video = scratch / "recording.mp4"
    run(["ffmpeg", "-hide_banner", "-y", "-v", "error", "-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30:duration=6", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=6", "-map", "0:v", "-map", "1:a", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-g", "60", "-keyint_min", "60", "-sc_threshold", "0", "-bf", "2", "-c:a", "aac", "-b:a", "128k", video])
    exports = scratch / "parts"
    print(f"\n> {exe} --mcp", flush=True)
    proc = subprocess.Popen([str(exe), "--mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, creationflags=NO_WINDOW)
    assert proc.stdin is not None and proc.stdout is not None
    lines: queue.Queue[bytes] = queue.Queue()
    threading.Thread(target=lambda: [lines.put(line) for line in proc.stdout], daemon=True).start()
    next_id = 0

    def send(message: dict) -> None:
        proc.stdin.write((json.dumps(message) + "\n").encode())
        proc.stdin.flush()

    def request(method: str, params: dict) -> dict:
        nonlocal next_id
        next_id += 1
        send({"jsonrpc": "2.0", "id": next_id, "method": method, "params": params})
        deadline = time.monotonic() + 120
        while (left := deadline - time.monotonic()) > 0:
            try:
                message = json.loads(lines.get(timeout=left))
            except queue.Empty:
                break
            if message.get("id") == next_id:
                if "error" in message:
                    raise Failed(f"{method}: {message['error']}")
                return message["result"]
        raise Failed(f"{method}: no answer in 120 s")

    def expect(name: str, ok: bool, detail: object = "") -> None:
        print(f"{'PASS' if ok else 'FAIL'} {name}{f': {detail}' if detail != '' else ''}", flush=True)
        if not ok:
            proc.kill()
            raise Failed(f"the release program as agents use it: {name}")

    try:
        hello = request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "release-check", "version": "1"}})
        expect("initialize", hello["serverInfo"]["name"] == "mp4splitnjoin", hello["serverInfo"])
        send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        tools = [t["name"] for t in request("tools/list", {})["tools"]]
        expect("tools/list", "command_run" in tools and "command_batch" in tools and "render_frame" in tools, tools)
        opened = request("tools/call", {"name": "command_run", "arguments": {"id": "file.open", "args": {"path": str(video)}}})
        expect("file.open", not opened.get("isError"), json.dumps(opened.get("structuredContent", {}))[:160])
        batch = [{"id": "cut.exact"}, {"id": "split.here", "args": {"at": 3}}, {"id": "split.skip", "args": {"part": 1}}, {"id": "export.split", "args": {"folder": str(exports), "replace": True}}]
        split = request("tools/call", {"name": "command_batch", "arguments": {"commands": batch}})
        # kept parts are numbered in order, so the one kept part is -01
        written = sorted(p.name for p in exports.glob("*.mp4")) if exports.is_dir() else []
        expect("split at 3 s, skip part 1, export", not split.get("isError") and written == ["recording-01.mp4"], written)
        frame = request("tools/call", {"name": "render_frame", "arguments": {"at": 3, "width": 320}})
        expect("render_frame", frame["content"][0].get("mimeType") == "image/jpeg")
        proc.stdin.close()
        expect("ends when its input closes", proc.wait(timeout=30) == 0, f"exit {proc.returncode}")
    finally:
        if proc.poll() is None:
            proc.kill()

    def words(*args: str | Path) -> subprocess.CompletedProcess:
        print(f"\n> {exe} {' '.join(str(a) for a in args)}", flush=True)
        return subprocess.run([str(exe), *map(str, args)], capture_output=True, timeout=120, creationflags=NO_WINDOW)

    listed = words("commands")
    expect("commands, output captured", listed.returncode == 0 and any(c["id"] == "export.join" for c in json.loads(listed.stdout)["commands"]), f"exit {listed.returncode}")
    inspected = words("inspect", video)
    expect("inspect, output captured", inspected.returncode == 0 and json.loads(inspected.stdout)["frames"] == 180, inspected.stdout[:120])
    part = words("inspect", exports / "recording-01.mp4")
    expect("the exported part is the second half: 90 frames", part.returncode == 0 and json.loads(part.stdout)["frames"] == 90, part.stdout[:120])
    wrong = words("exec", "nope")
    expect("exec with a word it does not know exits 2", wrong.returncode == 2, wrong.stderr.decode(errors="replace").strip()[:120])


def main() -> int:
    args = sys.argv[1:]
    try:
        if args[:1] == ["ffmpeg"] and len(args) == 2:
            ffmpeg(Path(args[1]).resolve())
        elif args == ["rust"]:
            rust()
        elif args == ["check"]:
            check()
        elif args[:1] == ["package"] and len(args) == 2:
            package(Path(args[1]).resolve())
        elif args[:1] == ["draft"] and len(args) == 2:
            draft(Path(args[1]).resolve())
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except Failed as e:
        print(f"\nFAILED: {e}", file=sys.stderr, flush=True)
        return 1
    print("\nci.py: done", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
