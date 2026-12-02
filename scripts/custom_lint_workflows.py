#!/usr/bin/env python3
"""Check the GitHub workflows in .github/workflows for the rules that keep them safe to run.

Usage: python scripts/custom_lint_workflows.py

Fails when a workflow file:
- has a carriage return or a tab;
- has no top level `permissions:` (so the token would get the repository's default rights);
- runs an action not pinned to a full commit (`owner/repo@<40 hex>`) with its version in a comment
  (`# v7.0.1`); actions in this repository (`./...`) need no pin;
- checks out the code without `persist-credentials: false`;
- has a job without `timeout-minutes:`, unless the job calls a reusable workflow;
- puts `${{ ... }}` in a `run:` script, where an attacker's text (a branch name, a title) would run
  as code: pass such values through `env:` instead.

The checks read the files line by line, as GitHub writes and documents the keys checked; they are
not a YAML parser.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PINNED = re.compile(r"^\s*(?:-\s+)?uses:\s+[\w.-]+/[\w./-]+@[0-9a-f]{40}\s+#\s+v\d+(?:\.\d+)*\s*$")
LOCAL = re.compile(r"^\s*(?:-\s+)?uses:\s+\./")


def indent(line: str) -> int:
    return len(line) - len(line.lstrip(" "))


def check(path: Path) -> list[str]:
    raw = path.read_bytes()
    problems = []
    if b"\r" in raw:
        problems.append("carriage return")
    if b"\t" in raw:
        problems.append("tab")
    lines = raw.decode("utf-8").split("\n")
    if not any(line.startswith("permissions:") for line in lines):
        problems.append("no top level permissions:")
    # jobs: each key two spaces in under `jobs:`
    in_jobs, job, job_lines = False, None, []
    jobs: dict[str, list[str]] = {}
    for line in lines:
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" ") and not line.startswith("#"):
            in_jobs = False
        if in_jobs and re.match(r"^  [\w-]+:\s*$", line):
            job = line.strip().rstrip(":")
            jobs[job] = job_lines = []
        elif in_jobs and job:
            job_lines.append(line)
    for name, body in jobs.items():
        calls = any(re.match(r"^    uses:\s", line) for line in body)
        if not calls and not any(re.match(r"^    timeout-minutes:\s*\d+", line) for line in body):
            problems.append(f"job {name}: no timeout-minutes")
    run_indent = None
    for n, line in enumerate(lines, 1):
        stripped = line.strip()
        if "uses:" in stripped and stripped.lstrip("- ").startswith("uses:") and not LOCAL.match(line) and not PINNED.match(line):
            problems.append(f"line {n}: not pinned to a commit with its version: {stripped}")
        if re.search(r"uses:\s+actions/checkout@", line):
            following = lines[n : n + 6]
            if not any(re.match(r"^\s+persist-credentials:\s+false\s*$", f) for f in following):
                problems.append(f"line {n}: checkout without persist-credentials: false")
        if run_indent is not None:
            if stripped and indent(line) <= run_indent:
                run_indent = None
            elif "${{" in line:
                problems.append(f"line {n}: ${{{{ }}}} in a run: script")
        match = re.match(r"^(\s*)(?:-\s+)?run:\s*(.*)$", line)
        if match:
            if "${{" in match.group(2):
                problems.append(f"line {n}: ${{{{ }}}} in a run: script")
            if match.group(2).strip() in ("|", ">", "|-", ">-"):
                run_indent = indent(line)
    return problems


def main() -> int:
    files = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
    if not files:
        print("no workflow files in .github/workflows")
        return 1
    failed = 0
    for path in files:
        problems = check(path)
        for p in problems:
            print(f"{path.relative_to(ROOT).as_posix()}: {p}")
        failed += bool(problems)
    print(f"{len(files)} workflow files checked: {'ok' if not failed else f'{failed} with problems'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
