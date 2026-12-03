#!/usr/bin/env python3
"""Linux's release, as .github/workflows/release.yml makes it on GitHub's Linux runners: the
AppImage, and the source of the AppImage runtime each AppImage file begins with.

Usage:
    python3 scripts/ci_appimage.py package FOLDER   the release build; the libraries it needs (glibc
                                                    up to 2.35, libgcc and ALSA only, none bundled) and the
                                                    licence texts built into it; then
                                                    MP4-Split-N-Join-<version>-<arch>.AppImage and
                                                    its .zsync in FOLDER, the AppImage checked as
                                                    agents use it
    python3 scripts/ci_appimage.py source FOLDER    appimage-runtime-source.tar.xz in FOLDER

appimagetool and the runtime are downloaded at the dated releases pinned below and checked by
SHA-256. Standard library only; it shares ci.py's steps. Each command is printed before it runs,
with its output; the first failure stops with exit status 1.
"""

from __future__ import annotations

import importlib.util
import io
import os
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("ci", HERE / "ci.py")
assert _spec is not None and _spec.loader is not None
ci = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ci)
ROOT, Failed, run, sha256, download = ci.ROOT, ci.Failed, ci.run, ci.sha256, ci.download

RELEASES = "https://github.com/AppImage"
# appimagetool 1.9.1 and the runtime's release 20251108 (commit dd6cebed), each processor's file
# with the SHA-256 GitHub lists for it
TOOLS = {
    "x86_64": {
        "appimagetool": (f"{RELEASES}/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage", "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"),
        "runtime": (f"{RELEASES}/type2-runtime/releases/download/20251108/runtime-x86_64", "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"),
    },
    "aarch64": {
        "appimagetool": (f"{RELEASES}/appimagetool/releases/download/1.9.1/appimagetool-aarch64.AppImage", "f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158"),
        "runtime": (f"{RELEASES}/type2-runtime/releases/download/20251108/runtime-aarch64", "00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444"),
    },
}
RUNTIME_COMMIT = "dd6cebedcbddde9c82f89b011e8e1d40b6e43868"
# what the runtime is built from: its source at that commit, and the libfuse it fetches, patches
# and links in statically (scripts/common/install-dependencies.sh, with the SHA-256 it checks)
SOURCES = [
    (f"type2-runtime-{RUNTIME_COMMIT}.tar.gz", f"https://github.com/AppImage/type2-runtime/archive/{RUNTIME_COMMIT}.tar.gz", "f5fec23be76e50e2445ed2d018bac49b367490fc483c62c4637e99ec705d27ba"),
    ("fuse-3.15.0.tar.xz", "https://github.com/libfuse/libfuse/releases/download/fuse-3.15.0/fuse-3.15.0.tar.xz", "70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0"),
]
# the libraries the program may name: glibc's, libgcc's and ALSA's, which every Linux desktop has;
# the rest (Vulkan, OpenGL, Wayland, X11, fontconfig, VA-API, NVIDIA's) it opens when it starts
ALLOWED = {"libc.so.6", "libm.so.6", "libdl.so.2", "libpthread.so.0", "librt.so.1", "libgcc_s.so.1", "libasound.so.2", "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}
# the newest glibc the program may ask for, which the README and the release notes name: Ubuntu
# 22.04's, the runners' (hypot and hypotf are 2.35's)
GLIBC = (2, 35)
DESKTOP = """[Desktop Entry]
Type=Application
Name=MP4 Split N Join
Comment=Split MP4 recordings into parts and join parts of them, without re-encoding
Exec=mp4splitnjoin %F
Icon=mp4splitnjoin
Terminal=false
Categories=AudioVideo;Video;AudioVideoEditing;
MimeType=video/mp4;video/x-m4v;video/quicktime;
"""


def arch() -> str:
    machine = platform.machine()
    if machine not in TOOLS:
        raise Failed(f"no AppImage is made for {machine}")
    return machine


def needed_libraries(program: Path) -> list[str]:
    out = subprocess.run(["readelf", "--dynamic", str(program)], capture_output=True, text=True, check=True).stdout
    return sorted(line.split("[", 1)[1].split("]", 1)[0] for line in out.splitlines() if "(NEEDED)" in line)


def newest_glibc(program: Path) -> tuple[int, ...]:
    out = subprocess.run(["objdump", "--dynamic-syms", str(program)], capture_output=True, text=True, check=True).stdout
    return max(tuple(int(n) for n in v.split(".")) for v in re.findall(r"\bGLIBC_(\d+(?:\.\d+)+)", out))


def app_dir(program: Path, folder: Path) -> None:
    """The AppImage's contents: the program, its menu entry and icon, and AppRun starting it."""
    (folder / "usr" / "bin").mkdir(parents=True)
    shutil.copyfile(program, folder / "usr" / "bin" / "mp4splitnjoin")
    (folder / "usr" / "bin" / "mp4splitnjoin").chmod(0o755)
    (folder / "AppRun").symlink_to("usr/bin/mp4splitnjoin")
    (folder / "mp4splitnjoin.desktop").write_text(DESKTOP, encoding="utf-8", newline="\n")
    shutil.copyfile(ROOT / "assets" / "icon.png", folder / "mp4splitnjoin.png")
    (folder / ".DirIcon").symlink_to("mp4splitnjoin.png")


def package(out: Path) -> None:
    version, repository = ci.manifest()
    machine = arch()
    run(["cargo", "build", "--release", "--locked"])
    program = ROOT / "build" / "release" / "mp4splitnjoin"
    libraries = needed_libraries(program)
    print(f"{program.name} needs {libraries}", flush=True)
    if extra := sorted(set(libraries) - ALLOWED):
        raise Failed(f"{program.name} needs {extra}, which a desktop may lack; open them at run time instead")
    glibc = newest_glibc(program)
    print(f"{program.name} needs glibc {'.'.join(map(str, glibc))} or newer", flush=True)
    if glibc > GLIBC:
        raise Failed(f"{program.name} needs glibc {'.'.join(map(str, glibc))}, newer than the {'.'.join(map(str, GLIBC))} the README and the release notes name")
    built = program.read_bytes()
    for name in ("NOTICE", "LICENSE", "THIRD_PARTY_NOTICES.txt"):
        if (ROOT / name).read_bytes() not in built:
            raise Failed(f"{program.name} does not carry {name} whole")
    print(f"{program.name} carries NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt whole", flush=True)
    out.mkdir(parents=True, exist_ok=True)
    asset = out / f"MP4-Split-N-Join-{version}-{machine}.AppImage"
    owner, name = repository.split("/")
    with tempfile.TemporaryDirectory(prefix="mp4splitnjoin-appimage-") as scratch:
        work = Path(scratch)
        tool, runtime = work / "appimagetool.AppImage", work / f"runtime-{machine}"
        download(*TOOLS[machine]["appimagetool"], tool)
        download(*TOOLS[machine]["runtime"], runtime)
        tool.chmod(0o755)
        app_dir(program, work / "AppDir")
        # appimagetool runs unpacked, so building needs no FUSE; -u writes where AppImage managers
        # look for the newest release, and the .zsync beside the AppImage
        update = f"gh-releases-zsync|{owner}|{name}|latest|MP4-Split-N-Join-*-{machine}.AppImage.zsync"
        os.environ.update({"APPIMAGE_EXTRACT_AND_RUN": "1", "ARCH": machine, "VERSION": version})
        run([tool, "--no-appstream", "--runtime-file", runtime, "--updateinformation", update, work / "AppDir", asset], cwd=out)
    zsync = out / f"{asset.name}.zsync"
    if not asset.is_file() or not zsync.is_file():
        raise Failed(f"appimagetool made {sorted(p.name for p in out.iterdir())}, not {asset.name} and {zsync.name}")
    asset.chmod(0o755)
    # the AppImage as agents use it: started from the file, unpacked (no FUSE on the runner)
    with tempfile.TemporaryDirectory(prefix="mp4splitnjoin-release-check-") as scratch:
        ci.check_as_agents_use_it(asset, Path(scratch))
    print(f"\n{asset} ({asset.stat().st_size:,} bytes), SHA-256 {sha256(asset)}")


def source(out: Path) -> None:
    """The runtime's source and libfuse's in one archive, with a note on what each is."""
    out.mkdir(parents=True, exist_ok=True)
    note = (
        "The source of the AppImage runtime each MP4 Split N Join AppImage file begins with.\n\n"
        f"- type2-runtime-{RUNTIME_COMMIT}.tar.gz: the AppImage type 2 runtime (MIT licence) at its release 20251108, commit {RUNTIME_COMMIT} of https://github.com/AppImage/type2-runtime, with its build scripts and patches/libfuse/mount.c.diff, its change to libfuse.\n"
        "- fuse-3.15.0.tar.xz: libfuse 3.15.0 (its library under the GNU LGPL 2.1), from https://github.com/libfuse/libfuse/releases/tag/fuse-3.15.0, which the runtime links in statically with that change.\n\n"
        "BUILD.md in the runtime's source says how to build it, with a changed libfuse too. appimagetool 1.9.1 (https://github.com/AppImage/appimagetool) puts the runtime in front of the program's files.\n"
    )
    archive = out / "appimage-runtime-source.tar.xz"
    with tempfile.TemporaryDirectory(prefix="mp4splitnjoin-runtime-source-") as scratch:
        files = []
        for file, url, digest in SOURCES:
            download(url, digest, Path(scratch) / file)
            files.append((file, (Path(scratch) / file).read_bytes()))
        files.insert(0, ("README.txt", note.encode()))
        # the same bytes in, the same archive out: fixed times, owners and modes
        with tarfile.open(archive, "w:xz", format=tarfile.PAX_FORMAT) as t:
            for file, data in files:
                info = tarfile.TarInfo(f"appimage-runtime-source/{file}")
                info.size, info.mtime, info.mode, info.uid, info.gid = len(data), 0, 0o644, 0, 0
                t.addfile(info, io.BytesIO(data))
    print(f"{archive} ({archive.stat().st_size:,} bytes), SHA-256 {sha256(archive)}")


def main() -> int:
    args = sys.argv[1:]
    try:
        if args[:1] == ["package"] and len(args) == 2:
            package(Path(args[1]).resolve())
        elif args[:1] == ["source"] and len(args) == 2:
            source(Path(args[1]).resolve())
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except Failed as e:
        print(f"\nFAILED: {e}", file=sys.stderr, flush=True)
        return 1
    print("\nci_appimage.py: done", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
