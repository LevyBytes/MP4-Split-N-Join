#!/usr/bin/env python3
"""Check that no code file is longer than 512 lines and no line in one is wider than 512
characters.

Usage: python scripts/custom_lint_limits.py [ROOT]

Checks the Rust in `source/`, `tests/` and `build.rs`, the Python in `scripts/`, the workflows in
`.github/workflows/` and the TOML settings (`Cargo.toml`, `rustfmt.toml`, `.cargo/*.toml`). Every
physical line counts, comments and blank lines included; a file's last newline does not start
another line. Width is counted in characters, not bytes. The language packs
(`assets/languages/*.ftl`) are not held to the limits, prose (Markdown, one paragraph per line),
the licence texts and the generated THIRD_PARTY_NOTICES.txt are not checked. ROOT is the
repository (by default the folder above this script's).
"""

from __future__ import annotations

import sys
from pathlib import Path

MAX_LINES = 512
MAX_WIDTH = 512
PATTERNS = ["source/**/*.rs", "tests/**/*.rs", "build.rs", "scripts/*.py", ".github/workflows/*.yml", "*.toml", ".cargo/*.toml"]


def files(root: Path) -> list[Path]:
    found: set[Path] = set()
    for pattern in PATTERNS:
        found.update(p for p in root.glob(pattern) if p.is_file())
    return sorted(found)


def check(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    lines = text.split("\n")
    if text.endswith("\n"):
        lines.pop()
    problems = []
    if len(lines) > MAX_LINES:
        problems.append(f"{len(lines)} lines, more than {MAX_LINES}")
    for n, line in enumerate(lines, 1):
        if len(line) > MAX_WIDTH:
            problems.append(f"line {n}: {len(line)} characters, more than {MAX_WIDTH}")
    return problems


def main() -> int:
    root = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    checked = files(root)
    if not checked:
        print(f"no code files under {root}")
        return 1
    failed = 0
    for path in checked:
        problems = check(path)
        for p in problems:
            print(f"{path.relative_to(root).as_posix()}: {p}")
        failed += bool(problems)
    print(f"{len(checked)} files checked: {'ok' if not failed else f'{failed} over the limits'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
