#!/usr/bin/env python3
"""Android's release, as .github/workflows/release.yml makes it, and its check, built with the Android
SDK's own tools: no Gradle.

Usage:
    python scripts/ci_android.py check                   clippy on the program for Android (64 bit
                                                         ARM), warnings as errors, and Android Lint
                                                         on the app around it (no finding passes)
    python scripts/ci_android.py package FOLDER [--debug-key]
                                                         the program for Android's 64 bit ARM and
                                                         x86-64 processors (each with 16 KB pages
                                                         and the licence texts whole), the app
                                                         around it (android/app/src/main, and
                                                         AccessKit's Java class from its crate), with
                                                         Android Lint, signed and checked, in FOLDER
                                                         as MP4-Split-N-Join-<version>.apk; and the
                                                         Google Play bundle, checked by bundletool,
                                                         in build/android/bundle

It needs ANDROID_HOME (the SDK, with the packages pinned below: the NDK, the platform, build-tools and
cmdline-tools, for Android Lint and D8) and JAVA_HOME (Java 17 or newer, with its jmods). The signing key:
MP4_ANDROID_KEYSTORE (the key store file), MP4_ANDROID_KEY_ALIAS and MP4_ANDROID_KEY_PASSWORD;
--debug-key signs with the SDK's debug key instead, for a build to test on one's own phone
(MP4-Split-N-Join-<version>-debug-key.apk). bundletool, Google's tool for app bundles: the jar
MP4_BUNDLETOOL names, or the pinned release downloaded to build/android and checked by its SHA-256.
Standard library only; it shares ci.py's steps. Each command is printed before it runs, with its
output; the first failure stops with exit status 1. Outside GitHub's runs (CI not "true"), it also
checks Google's lists for newer versions of the pinned tools, so they are updated before a push.
"""

from __future__ import annotations

import importlib.util
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("ci", HERE / "ci.py")
assert _spec is not None and _spec.loader is not None
ci = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ci)
ROOT, Failed, run, sha256 = ci.ROOT, ci.Failed, ci.run, ci.sha256

NDK_VERSION = "30.0.16248370"
# the platform the app is compiled against (its android.jar and core-for-system-modules.jar)
PLATFORM = "android-37.0"
BUILD_TOOLS = "37.0.0"
# Android Lint 9.3.0 and D8 9.3.16, as the Android Gradle plugin 9.3 has them; the newer releases below
# carry a preview of Lint, so they were looked at and left
CMDLINE_TOOLS = "22.0"
CMDLINE_TOOLS_LEFT = {"23.0": "Lint 9.4.0-rc01", "24.0": "Lint 9.6.0-alpha08"}
BUNDLETOOL = "1.18.3"
BUNDLETOOL_SHA256 = "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29"
BUNDLETOOL_URL = f"https://github.com/google/bundletool/releases/download/{BUNDLETOOL}/bundletool-all-{BUNDLETOOL}.jar"
# Android 8.0: AAudio, which the sound plays through, came with it; Android 17 the target, as the manifest says
MIN_API = 26
TARGET_API = 37
# each Android processor, as Android names it and as Rust does
ABIS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}
# Google Play asks for 16 KB pages on Android 15 and later; every loadable part is aligned to them
PAGE = 16384
MAIN = ROOT / "android" / "app" / "src" / "main"
OUT = ROOT / "build" / "android"
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""
# the date every file added to the app and its bundle carries, so two builds of the same code match
ZIP_DATE = (1981, 1, 1, 1, 1, 2)
MANIFEST_HEAD = '<manifest xmlns:android="http://schemas.android.com/apk/res/android"'
# Lint's own attributes (tools:ignore and the like), which the app itself does not carry
TOOLS_ATTRIBUTE = re.compile(r'\s+(?:xmlns:tools|tools:[A-Za-z]+)="[^"]*"')
# the files a bundle keeps uncompressed, as the Android Gradle plugin lists them: media and others already compressed
STORED = "3g2 3gp 3gpp 3gpp2 aac amr awb gif imy jet jpeg jpg m4a m4v mid midi mkv mp2 mp3 mp4 mpeg mpg ogg opus png rtttl smf tflite wav webm webp wma wmv xmf".split()
# faults planted in a copy of the app, which Lint must find, or it is not reading the app
LINT_GUARD = {"NewApi", "DefaultLocale", "MissingTranslation"}


def need(name: str) -> Path:
    value = os.environ.get(name)
    if not value or not Path(value).is_dir():
        raise Failed(f"{name} must name a folder (see scripts/ci_android.py)")
    return Path(value)


def sdk(*parts: str, package: str) -> Path:
    """`parts` in the Android SDK, which the SDK's `package` brings."""
    path = need("ANDROID_HOME").joinpath(*parts)
    if not path.exists():
        raise Failed(f"no {path} (install \"{package}\" with the SDK's sdkmanager)")
    return path


def build_tool(name: str) -> Path:
    return sdk("build-tools", BUILD_TOOLS, name, package=f"build-tools;{BUILD_TOOLS}")


def cmdline_tool(*parts: str) -> Path:
    return sdk("cmdline-tools", CMDLINE_TOOLS, *parts, package=f"cmdline-tools;{CMDLINE_TOOLS}")


def android_jar(name: str = "android.jar") -> Path:
    return sdk("platforms", PLATFORM, name, package=f"platforms;{PLATFORM}")


def java(tool: str = "java") -> Path:
    return need("JAVA_HOME") / "bin" / f"{tool}{EXE}"


def ndk_bin() -> Path:
    # the pinned NDK in the SDK, not ANDROID_NDK_HOME, which GitHub's runners set to their own
    host = {"nt": "windows-x86_64"}.get(os.name, "darwin-x86_64" if platform.system() == "Darwin" else "linux-x86_64")
    return sdk("ndk", NDK_VERSION, "toolchains", "llvm", "prebuilt", host, "bin", package=f"ndk;{NDK_VERSION}")


def for_target(triple: str) -> None:
    """The NDK's compiler and linker for `triple`, at Android 8.0's API, for cargo and the C parts."""
    bin_dir = ndk_bin()
    clang = bin_dir / f"{triple}{MIN_API}-clang{'.cmd' if WINDOWS else ''}"
    under, upper = triple.replace("-", "_"), triple.replace("-", "_").upper()
    os.environ[f"CC_{under}"] = str(clang)
    os.environ[f"CXX_{under}"] = str(bin_dir / f"{triple}{MIN_API}-clang++{'.cmd' if WINDOWS else ''}")
    os.environ[f"AR_{under}"] = str(bin_dir / f"llvm-ar{EXE}")
    os.environ[f"CARGO_TARGET_{upper}_LINKER"] = str(clang)
    os.environ[f"CARGO_TARGET_{upper}_RUSTFLAGS"] = f"-Clink-arg=-Wl,-z,max-page-size={PAGE} -Clink-arg=-Wl,--build-id=sha1"


def version_code(version: str) -> int:
    major, minor, patch = (int(n) for n in version.split("."))
    return major * 1_000_000 + minor * 1_000 + patch


def licence_texts() -> list[bytes]:
    return [(ROOT / name).read_bytes() for name in ("NOTICE", "LICENSE", "THIRD_PARTY_NOTICES.txt")]


def library(abi: str, triple: str) -> Path:
    """The program as Android loads it for `abi`: checked for 16 KB pages and its licence texts, then
    stripped of its symbol table, as the app carries it."""
    for_target(triple)
    run(["cargo", "rustc", "--locked", "--release", "--lib", "--target", triple, "--crate-type", "cdylib"])
    built = ROOT / "build" / triple / "release" / "libmp4splitnjoin.so"
    headers = subprocess.run([str(ndk_bin() / f"llvm-readelf{EXE}"), "--program-headers", "--wide", str(built)], capture_output=True, text=True, check=True).stdout
    loads = [line.split() for line in headers.splitlines() if line.strip().startswith("LOAD")]
    if not loads or any(int(parts[-1], 16) < PAGE for parts in loads):
        raise Failed(f"{built.name} for {abi} is not aligned to {PAGE} byte pages: {[p[-1] for p in loads]}")
    stripped = OUT / "app" / "lib" / abi / "libmp4splitnjoin.so"
    stripped.parent.mkdir(parents=True, exist_ok=True)
    run([ndk_bin() / f"llvm-strip{EXE}", "--strip-unneeded", "-o", stripped, built])
    data = stripped.read_bytes()
    if not all(text in data for text in licence_texts()):
        raise Failed(f"{stripped.name} for {abi} does not carry NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt whole")
    print(f"{abi}: {stripped.name} ({len(data):,} bytes, stripped) has {PAGE} byte pages and carries NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt whole", flush=True)
    return stripped


def manifest(source: Path, folder: Path, for_lint: bool) -> Path:
    """The manifest in `source` with the version from Cargo.toml, added on its first line so Lint's
    line numbers stay the source's; for the app, without Lint's own attributes."""
    version, _ = ci.manifest()
    text = (source / "AndroidManifest.xml").read_text(encoding="utf-8")
    if text.count(MANIFEST_HEAD) != 1:
        raise Failed(f"the manifest's first line is not {MANIFEST_HEAD}")
    sdk_line = f'<uses-sdk android:minSdkVersion="{MIN_API}" android:targetSdkVersion="{TARGET_API}" />'
    if sdk_line not in text:
        raise Failed(f"the manifest does not say {sdk_line}, as scripts/ci_android.py builds for")
    text = text.replace(MANIFEST_HEAD, f'{MANIFEST_HEAD} android:versionCode="{version_code(version)}" android:versionName="{version}"')
    if not for_lint:
        text = TOOLS_ATTRIBUTE.sub("", text)
    out = folder / "AndroidManifest.xml"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8", newline="\n")
    return out


def java_base() -> Path:
    """java.base made from the platform's core-for-system-modules.jar, as the Android Gradle plugin
    makes it, so the Java code is compiled against Android's own Java library, not the JDK's."""
    folder = OUT / "java-base"
    image = folder / "image"
    core = android_jar("core-for-system-modules.jar")
    release = (need("JAVA_HOME") / "release").read_text(encoding="utf-8")
    jdk = re.search(r'JAVA_VERSION="([^"]+)"', release)
    if not jdk:
        raise Failed("JAVA_HOME's release file names no JAVA_VERSION")
    made = f"{PLATFORM} {sha256(core)} {jdk.group(1)}"
    if (folder / "made.txt").is_file() and (folder / "made.txt").read_text(encoding="utf-8") == made:
        return image
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    jar = folder / "core-for-system-modules.jar"
    shutil.copyfile(core, jar)
    # the jar has no module-info: one exporting each of its packages is compiled onto it
    with zipfile.ZipFile(jar) as z:
        packages = sorted({n.rsplit("/", 1)[0].replace("/", ".") for n in z.namelist() if n.endswith(".class") and "/" in n})
    info = folder / "module" / "module-info.java"
    info.parent.mkdir()
    info.write_text("module java.base {\n" + "".join(f"    exports {p};\n" for p in packages) + "}\n", encoding="utf-8", newline="\n")
    run([java("javac"), "--system=none", f"--patch-module=java.base={jar}", "-d", info.parent, info])
    with zipfile.ZipFile(jar, "a") as z:
        z.write(info.parent / "module-info.class", "module-info.class")
    # jlink takes a java.base only at its own JDK's version and for its own platform
    jmods = need("JAVA_HOME") / "jmods" / "java.base.jmod"
    if not jmods.is_file():
        raise Failed(f"JAVA_HOME has no {jmods.name}: a JDK with its jmods is needed")
    described = subprocess.run([str(java("jmod")), "describe", str(jmods)], capture_output=True, text=True, check=True).stdout
    target = re.search(r"^platform (\S+)", described, re.M)
    if not target:
        raise Failed(f"jmod describe names no platform for {jmods}")
    (folder / "jmods").mkdir()
    run([java("jmod"), "create", "--module-version", jdk.group(1), "--target-platform", target.group(1), "--class-path", jar, folder / "jmods" / "java.base.jmod"])
    run([java("jlink"), "--module-path", folder / "jmods", "--add-modules", "java.base", "--output", image, "--disable-plugin", "system-modules"])
    shutil.copyfile(need("JAVA_HOME") / "lib" / "jrt-fs.jar", image / "lib" / "jrt-fs.jar")
    (folder / "made.txt").write_text(made, encoding="utf-8", newline="\n")
    return image


def compile_java(sources: list[Path], classes: Path) -> None:
    """The Java code as the Android Gradle plugin compiles Java 9 and newer: against java_base(), with
    text joined by StringBuilder calls rather than invokedynamic, which D8 would rewrite otherwise."""
    shutil.rmtree(classes, ignore_errors=True)
    classes.mkdir(parents=True)
    run([java("javac"), "-source", "17", "-target", "17", "--system", java_base(), "-classpath", android_jar(), "-encoding", "UTF-8",
         "-XDstringConcat=inline", "-d", classes, *sources])


def accesskit_java() -> Path:
    """AccessKit's one Java class for its Android adapter (source/android/access.rs), from the source
    of the accesskit_android version Cargo.lock pins, as Cargo fetched it: compiled into the app with
    the app's own code, and not given to Lint, which reads the app's code only."""
    try:
        listed = subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", ABIS["arm64-v8a"]],
                                capture_output=True, text=True, encoding="utf-8", check=True, cwd=ROOT).stdout
    except subprocess.CalledProcessError as e:
        raise Failed(f"cargo metadata failed: {e.stderr.strip()}") from e
    crate = next((p for p in json.loads(listed)["packages"] if p["name"] == "accesskit_android"), None)
    if crate is None:
        raise Failed("Cargo.toml names no accesskit_android for Android")
    source = Path(crate["manifest_path"]).parent / "java" / "dev" / "accesskit" / "android" / "Delegate.java"
    if not source.is_file():
        raise Failed(f"accesskit_android {crate['version']} has no {source}")
    return source


def lint_run(name: str, main: Path) -> set[str]:
    """Android Lint on the app in `main`, described to it file by file (given a folder of sources,
    Lint reads none of them and finds nothing); its findings printed, their rules returned."""
    folder = OUT / "lint" / name
    shutil.rmtree(folder, ignore_errors=True)
    lint_manifest = manifest(main, folder, for_lint=True)
    sources = sorted((main / "java").rglob("*.java"))
    compile_java(sources, folder / "classes")
    files = "".join(f'    <src file="{s.as_posix()}" />\n' for s in sources)
    project = folder / "project.xml"
    project.write_text(f"""<?xml version="1.0" encoding="UTF-8"?>
<project>
  <sdk dir="{need('ANDROID_HOME').as_posix()}" />
  <module name="app" android="true" library="false" compile-sdk-version="{TARGET_API}">
    <manifest file="{lint_manifest.as_posix()}" />
    <resource file="{(main / 'res').as_posix()}" />
{files}    <classpath file="{android_jar().as_posix()}" />
    <classes file="{(folder / 'classes').as_posix()}" />
  </module>
</project>
""", encoding="utf-8", newline="\n")
    report = folder / "lint.sarif"
    run([cmdline_tool("bin", f"lint{'.bat' if WINDOWS else ''}"), "--project", project, "--sarif", report])
    found = [r for each in json.loads(report.read_text(encoding="utf-8")).get("runs", []) for r in each.get("results") or []]
    for r in found:
        where = r.get("locations", [{}])[0].get("physicalLocation", {})
        print(f"Lint {r.get('ruleId')}: {Path(where.get('artifactLocation', {}).get('uri', '?')).name}:{where.get('region', {}).get('startLine')}: {r.get('message', {}).get('text')}", flush=True)
    return {r.get("ruleId") for r in found}


def lint() -> None:
    if lint_run("app", MAIN):
        raise Failed("Android Lint has findings")
    print("Android Lint: no finding", flush=True)
    # the guard: a copy of the app with a call needing Android 10, text lowered in no named language
    # and a message no language pack has; Lint must find each
    guard = OUT / "lint-guard" / "main"
    shutil.rmtree(guard.parent, ignore_errors=True)
    shutil.copytree(MAIN, guard)
    (guard / "java" / "levybytes" / "mp4snj" / "LintGuard.java").write_text(
        "package levybytes.mp4snj;\n\nfinal class LintGuard {\n    static String planted(android.content.Context context) {\n"
        "        android.provider.MediaStore.getExternalVolumeNames(context);\n        return \"X\".toLowerCase();\n    }\n}\n", encoding="utf-8", newline="\n")
    (guard / "res" / "values" / "lint_guard.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n    <string name="lint_guard_planted">Planted</string>\n</resources>\n', encoding="utf-8", newline="\n")
    missed = LINT_GUARD - lint_run("guard", guard)
    if missed:
        raise Failed(f"Android Lint did not find the faults planted in a copy of the app ({', '.join(sorted(missed))}): it may not be reading the app")
    print(f"Android Lint found the faults planted in a copy of the app: {', '.join(sorted(LINT_GUARD))}", flush=True)


def vkey(version: str) -> tuple[int, ...]:
    return tuple(int(n) for n in re.findall(r"\d+", version))


def newer_versions() -> None:
    """Outside GitHub's runs: newer stable versions of the pinned tools, from Google's lists, fail the
    run here, so they are updated before a push; GitHub's runs leave it out, so a release elsewhere
    never fails a run that changed nothing."""
    if os.environ.get("CI") == "true":
        return
    try:
        with urllib.request.urlopen("https://dl.google.com/android/repository/repository2-3.xml", timeout=60) as answer:
            xml = answer.read().decode("utf-8")
        with urllib.request.urlopen("https://api.github.com/repos/google/bundletool/releases/latest", timeout=60) as answer:
            bundletool = json.loads(answer.read()).get("tag_name", "")
    except OSError as e:
        print(f"warning: the pinned tools' versions were not checked: {e}", flush=True)
        return
    channels = dict(re.findall(r'<channel id="(channel-\d+)">(\w+)</channel>', xml))
    stable: dict[str, list[str]] = {}
    for path, body in re.findall(r'<remotePackage path="([^"]+)"[^>]*>(.*?)</remotePackage>', xml, re.S):
        ref = re.search(r'<channelRef ref="(channel-\d+)"/>', body)
        name, _, version = path.partition(";")
        if ref and channels.get(ref.group(1)) == "stable" and re.fullmatch(r"(android-)?\d+(\.\d+)*", version):
            stable.setdefault(name, []).append(version)
    platforms = [vkey(v)[0] for v in stable.get("platforms", [])]
    pinned = [("NDK", stable.get("ndk", []), NDK_VERSION), ("build-tools", stable.get("build-tools", []), BUILD_TOOLS),
              ("cmdline-tools", [v for v in stable.get("cmdline-tools", []) if v not in CMDLINE_TOOLS_LEFT], CMDLINE_TOOLS),
              ("the platform", [str(n) for n in platforms], str(TARGET_API)), ("bundletool", [bundletool] if re.fullmatch(r"[\d.]+", bundletool) else [], BUNDLETOOL)]
    newer = [f"{what} {max(found, key=vkey)} (pinned: {pin})" for what, found, pin in pinned if found and vkey(max(found, key=vkey)) > vkey(pin)]
    if newer:
        raise Failed("newer versions of the pinned tools are out; update them in scripts/ci_android.py and the workflows: " + "; ".join(newer))
    print("The pinned tools are the newest stable versions on Google's lists", flush=True)


def check() -> None:
    for_target(ABIS["arm64-v8a"])
    run(["cargo", "clippy", "--locked", "--lib", "--target", ABIS["arm64-v8a"], "--", "-D", "warnings"])
    lint()
    newer_versions()


def bundletool() -> Path:
    """The jar MP4_BUNDLETOOL names, checked and never replaced, or the pinned release downloaded."""
    given = os.environ.get("MP4_BUNDLETOOL")
    if given:
        if not Path(given).is_file() or sha256(Path(given)) != BUNDLETOOL_SHA256:
            raise Failed(f"MP4_BUNDLETOOL ({given}) is not bundletool {BUNDLETOOL}, SHA-256 {BUNDLETOOL_SHA256}")
        return Path(given)
    jar = OUT / "tools" / f"bundletool-all-{BUNDLETOOL}.jar"
    jar.parent.mkdir(parents=True, exist_ok=True)
    ci.download(BUNDLETOOL_URL, BUNDLETOOL_SHA256, jar)
    return jar


def add(z: zipfile.ZipFile, name: str, data: bytes, stored: bool) -> None:
    info = zipfile.ZipInfo(name, ZIP_DATE)
    info.compress_type = zipfile.ZIP_STORED if stored else zipfile.ZIP_DEFLATED
    z.writestr(info, data)


def apk_checks(apk: Path) -> None:
    """The manifest and libraries in `apk` as Android and Google Play need them."""
    version, _ = ci.manifest()
    badging = subprocess.run([str(build_tool(f"aapt2{EXE}")), "dump", "badging", str(apk)], capture_output=True, text=True, check=True).stdout
    for want in (f"package: name='levybytes.mp4snj' versionCode='{version_code(version)}' versionName='{version}'", f"minSdkVersion:'{MIN_API}'", f"targetSdkVersion:'{TARGET_API}'"):
        if want not in badging:
            raise Failed(f"the app's manifest does not say {want}")
    tree = subprocess.run([str(build_tool(f"aapt2{EXE}")), "dump", "xmltree", "--file", "AndroidManifest.xml", str(apk)], capture_output=True, text=True, check=True).stdout
    if "extractNativeLibs(0x010104ea)=false" not in tree or "schemas.android.com/tools" in tree:
        raise Failed("the app's manifest must set extractNativeLibs to false and carry none of Lint's attributes")
    with zipfile.ZipFile(apk) as z:
        libraries = sorted(i.filename for i in z.infolist() if i.filename.endswith(".so"))
        if libraries != sorted(f"lib/{abi}/libmp4splitnjoin.so" for abi in ABIS):
            raise Failed(f"the app holds {libraries}")
        if any(z.getinfo(name).compress_type != zipfile.ZIP_STORED or not all(t in z.read(name) for t in licence_texts()) for name in libraries):
            raise Failed("each library in the app must be stored uncompressed and carry NOTICE, LICENSE and THIRD_PARTY_NOTICES.txt whole")
        # the program looks AccessKit's class up as the app starts, and stops there if it is missing
        if b"Ldev/accesskit/android/Delegate;" not in z.read("classes.dex"):
            raise Failed("the app's code lacks AccessKit's dev.accesskit.android.Delegate, which screen readers need")
    print("The app's manifest, libraries and code are as Android and Google Play need them", flush=True)


def sign(unsigned: Path, signed: Path, debug_key: bool) -> None:
    signer = [java(), "-jar", build_tool("lib") / "apksigner.jar"]
    if debug_key:
        home = Path(os.environ.get("ANDROID_USER_HOME") or Path.home() / ".android")
        key = ["--ks", home / "debug.keystore", "--ks-key-alias", "androiddebugkey", "--ks-pass", "pass:android", "--key-pass", "pass:android"]
    else:
        for name in ("MP4_ANDROID_KEYSTORE", "MP4_ANDROID_KEY_ALIAS", "MP4_ANDROID_KEY_PASSWORD"):
            if not os.environ.get(name):
                raise Failed(f"{name} is not set: the release's signing key (or --debug-key for a test build)")
        key = ["--ks", os.environ["MP4_ANDROID_KEYSTORE"], "--ks-key-alias", os.environ["MP4_ANDROID_KEY_ALIAS"], "--ks-pass", "env:MP4_ANDROID_KEY_PASSWORD", "--key-pass", "env:MP4_ANDROID_KEY_PASSWORD"]
    run([*signer, "sign", *key, "--out", signed, unsigned])
    run([*signer, "verify", "--verbose", "--print-certs", signed])
    run([build_tool(f"zipalign{EXE}"), "-c", "-P", "16", "4", signed])


def bundle(linked: Path, dex: Path, libraries: dict[str, Path], version: str) -> None:
    """The Google Play bundle, from the same linked resources, code and libraries as the app, made
    and checked by bundletool: valid, and split as Google Play splits it for each phone."""
    folder = OUT / "bundle"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    # the bundle's resources converted from the app's, which hold no source paths or comments
    proto = folder / "proto.apk"
    run([build_tool(f"aapt2{EXE}"), "convert", "--output-format", "proto", "-o", proto, linked])
    module = folder / "base.zip"
    with zipfile.ZipFile(proto) as src, zipfile.ZipFile(module, "w") as z:
        for name in sorted(src.namelist()):
            add(z, "manifest/AndroidManifest.xml" if name == "AndroidManifest.xml" else name, src.read(name), stored=False)
        add(z, "dex/classes.dex", dex.read_bytes(), stored=False)
        for abi, path in libraries.items():
            add(z, f"lib/{abi}/libmp4splitnjoin.so", path.read_bytes(), stored=False)
    # the Android Gradle plugin's settings: the default splits, libraries uncompressed on 16 KB pages,
    # Google Play's archiving, and media files stored as they are (each extension in either case)
    config = folder / "BundleConfig.json"
    stored = ["**." + "".join(f"[{c}{c.upper()}]" if c.isalpha() else c for c in ext) for ext in STORED]
    config.write_text(json.dumps({"optimizations": {"splitsConfig": {}, "uncompressNativeLibraries": {"enabled": True, "alignment": "PAGE_ALIGNMENT_16K"}, "storeArchive": {"enabled": True}},
                                  "compression": {"uncompressedGlob": stored}}, indent=2), encoding="utf-8", newline="\n")
    aab = folder / f"MP4-Split-N-Join-{version}.aab"
    tool = [java(), "-jar", bundletool()]
    run([*tool, "build-bundle", f"--modules={module}", f"--config={config}", f"--output={aab}"])
    run([*tool, "validate", f"--bundle={aab}"])
    apks = folder / "split.apks"
    run([*tool, "build-apks", f"--bundle={aab}", f"--output={apks}"])
    with zipfile.ZipFile(apks) as z:
        splits = sorted(n for n in z.namelist() if n.endswith(".apk"))
    for abi in ("arm64_v8a", "x86_64"):
        if f"splits/base-{abi}.apk" not in splits:
            raise Failed(f"bundletool made no split for {abi}: {splits}")
    print(f"{aab} ({aab.stat().st_size:,} bytes): valid, {len(splits)} split APKs", flush=True)


def package(out: Path, debug_key: bool) -> None:
    version, _ = ci.manifest()
    shutil.rmtree(OUT / "app", ignore_errors=True)
    libraries = {abi: library(abi, triple) for abi, triple in ABIS.items()}
    lint()
    app = OUT / "app"
    # resources and manifest
    run([build_tool(f"aapt2{EXE}"), "compile", "--dir", MAIN / "res", "-o", app / "res.zip"])
    linked = app / "linked.apk"
    run([build_tool(f"aapt2{EXE}"), "link", "-o", linked, "-I", android_jar(), "--manifest", manifest(MAIN, app / "manifest", for_lint=False), app / "res.zip"])
    # code: the app's, and AccessKit's class for screen readers
    compile_java([*sorted((MAIN / "java").rglob("*.java")), accesskit_java()], app / "classes")
    (app / "dex").mkdir()
    run([java(), "-cp", cmdline_tool("lib", "r8.jar"), "com.android.tools.r8.D8", "--release", "--min-api", str(MIN_API), "--lib", android_jar(),
         "--output", app / "dex", *sorted((app / "classes").rglob("*.class"))])
    dex = app / "dex" / "classes.dex"
    # the app: resources, code, and the libraries uncompressed, aligned to 16 KB pages, then signed
    unaligned = app / "unaligned.apk"
    with zipfile.ZipFile(linked) as src, zipfile.ZipFile(unaligned, "w") as z:
        for info in src.infolist():
            z.writestr(info, src.read(info.filename))
        add(z, "classes.dex", dex.read_bytes(), stored=False)
        for abi, path in libraries.items():
            add(z, f"lib/{abi}/libmp4splitnjoin.so", path.read_bytes(), stored=True)
    aligned = app / "aligned.apk"
    run([build_tool(f"zipalign{EXE}"), "-f", "-P", "16", "4", unaligned, aligned])
    out.mkdir(parents=True, exist_ok=True)
    signed = out / f"MP4-Split-N-Join-{version}{'-debug-key' if debug_key else ''}.apk"
    sign(aligned, signed, debug_key)
    apk_checks(signed)
    bundle(linked, dex, libraries, version)
    newer_versions()
    print(f"\n{signed} ({signed.stat().st_size:,} bytes), SHA-256 {sha256(signed)}")


def main() -> int:
    args = sys.argv[1:]
    try:
        if args == ["check"]:
            check()
        elif args[:1] == ["package"] and len(args) in (2, 3) and args[2:] in ([], ["--debug-key"]):
            package(Path(args[1]).resolve(), args[2:] == ["--debug-key"])
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except Failed as e:
        print(f"\nFAILED: {e}", file=sys.stderr, flush=True)
        return 1
    print("\nci_android.py: done", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
