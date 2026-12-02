#!/usr/bin/env python3
"""The steps the GitHub workflows run (.github/workflows/checks.yml and release.yml), kept here so
they run the same way, and can be checked, on a developer's machine.

Usage:
    python scripts/ci.py ffmpeg FOLDER     download the pinned ffmpeg build, check its SHA-256,
                                           unpack ffmpeg.exe and ffprobe.exe into FOLDER/bin and
                                           put that first on PATH (GitHub's too, for later steps)
    python scripts/ci.py check             formatting, clippy, every test, the workflow and file
                                           size checks
    python scripts/ci.py package FOLDER    the release build, its version resource, the program as
                                           agents use it, then the zip, SHA256SUMS.txt and
                                           RELEASE_NOTES.md in FOLDER

Standard library only. Each command is printed before it runs, with its output; the first failure
stops with exit status 1. In a workflow step (GITHUB_OUTPUT set), package also gives the release's
tag, v<the version in Cargo.toml>, as the step's output `tag`.
"""

from __future__ import annotations

import hashlib
import json
import os
import queue
import struct
import subprocess
import sys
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


def ffmpeg(folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    archive = folder / "ffmpeg.zip"
    if not archive.is_file() or sha256(archive) != FFMPEG_SHA256:
        for attempt in range(1, 4):
            print(f"Downloading {FFMPEG_URL} (attempt {attempt})", flush=True)
            try:
                with urllib.request.urlopen(FFMPEG_URL, timeout=120) as response, archive.open("wb") as out:
                    while block := response.read(1 << 20):
                        out.write(block)
                break
            except OSError as e:
                print(f"download failed: {e}", flush=True)
                if attempt == 3:
                    raise Failed("ffmpeg could not be downloaded") from e
                time.sleep(10 * attempt)
    got = sha256(archive)
    if got != FFMPEG_SHA256:
        raise Failed(f"ffmpeg.zip has SHA-256 {got}, not the pinned {FFMPEG_SHA256}")
    print(f"ffmpeg.zip SHA-256 {got}: as pinned")
    bin_dir = folder / "bin"
    bin_dir.mkdir(exist_ok=True)
    with zipfile.ZipFile(archive) as z:
        for wanted in ("ffmpeg.exe", "ffprobe.exe"):
            names = [n for n in z.namelist() if n.endswith(f"/bin/{wanted}")]
            if len(names) != 1:
                raise Failed(f"ffmpeg.zip holds {len(names)} copies of bin/{wanted}")
            # written under its own name only, whatever the path inside the archive
            (bin_dir / wanted).write_bytes(z.read(names[0]))
    os.environ["PATH"] = f"{bin_dir}{os.pathsep}{os.environ.get('PATH', '')}"
    if github_path := os.environ.get("GITHUB_PATH"):
        with open(github_path, "a", encoding="utf-8") as f:
            f.write(f"{bin_dir}\n")
    run([bin_dir / "ffmpeg.exe", "-hide_banner", "-version"])


# ---- check -------------------------------------------------------------------------------------


def check() -> None:
    run(["cargo", "fmt", "--all", "--check"])
    run(["cargo", "clippy", "--all-targets", "--locked", "--", "-D", "warnings"])
    run(["cargo", "test", "--locked"])
    run(python("custom_lint_workflows.py"))
    run(python("custom_lint_limits.py"))


# ---- package -----------------------------------------------------------------------------------


def package(out: Path) -> None:
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    version = manifest["version"]
    repository = manifest["repository"].removeprefix("https://github.com/")
    run(["cargo", "build", "--release", "--locked"])
    meta = subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT, capture_output=True, check=True, creationflags=NO_WINDOW)
    exe = Path(json.loads(meta.stdout)["target_directory"]) / "release" / "mp4splitnjoin.exe"
    check_version_resource(exe, version)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mp4splitnjoin-release-check-") as scratch:
        check_as_agents_use_it(exe, Path(scratch))
    name = f"MP4-Split-N-Join-{version}-windows-x64"
    archive = out / f"{name}.zip"
    files = [(exe, "mp4splitnjoin.exe"), (ROOT / "LICENSE", "LICENSE"), (ROOT / "NOTICE", "NOTICE"), (ROOT / "THIRD_PARTY_NOTICES.txt", "THIRD_PARTY_NOTICES.txt")]
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for source, inside in files:
            z.write(source, f"{name}/{inside}")
    digest = sha256(archive)
    (out / "SHA256SUMS.txt").write_text(f"{digest}  {archive.name}\n", encoding="utf-8", newline="\n")
    (out / "RELEASE_NOTES.md").write_text(release_notes(version, archive.name, repository), encoding="utf-8", newline="\n")
    print(f"\n{archive} ({archive.stat().st_size:,} bytes), SHA-256 {digest}")
    if github_output := os.environ.get("GITHUB_OUTPUT"):
        with open(github_output, "a", encoding="utf-8") as f:
            f.write(f"tag=v{version}\n")
        print(f"the release's tag: v{version}")


def release_notes(version: str, archive: str, repository: str) -> str:
    return (
        f"{PRODUCT} {version} for Windows, 64 bit.\n\n"
        f"Unzip `{archive}` anywhere and run `mp4splitnjoin.exe`; it needs no installation. It writes nothing beside itself unless you turn on Remember settings in ⋯; then its settings are kept in `mp4splitnjoin.json` next to it, so removing it is deleting its folder.\n\n"
        f"To check the download, compare its SHA-256 with `SHA256SUMS.txt`, or run `gh attestation verify {archive} --repo {repository}`, which shows it was built by this repository's release workflow from the commit the tag `v{version}` marks.\n\n"
        "This release is not code signed, so Windows SmartScreen may warn the first time it runs: choose More info, then Run anyway.\n"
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
        elif args == ["check"]:
            check()
        elif args[:1] == ["package"] and len(args) == 2:
            package(Path(args[1]).resolve())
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
