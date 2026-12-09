#!/usr/bin/env python3
"""Verify that mutation testing left no change behind.

The agent applies one mutation at a time, runs the locked executable
specification, and restores the file. This script proves that the worktree is
clean after the last mutation and that the agreed specification still matches
its lock.

It does not run the mutations. The fresh agent runs them and reports the matrix.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

USAGE = "usage: check.py verify <repo> <lock-file> <spec-lock-check.py> --report <report-file>"


def git(root: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=root, capture_output=True)


def main(argv: list[str]) -> int:
    if len(argv) != 6 or argv[0] != "verify" or argv[4] != "--report":
        print(USAGE, file=sys.stderr)
        return 2

    repo, lock_file, spec_lock, report = argv[1], argv[2], argv[3], Path(argv[5])
    root_result = git(Path(repo), "rev-parse", "--show-toplevel")
    if root_result.returncode != 0:
        print(f"not a git repository: {repo}", file=sys.stderr)
        return 1
    root = Path(root_result.stdout.decode().strip())

    status = git(root, "status", "--porcelain", "--untracked-files=no")
    if status.returncode != 0:
        print("cannot read the worktree status", file=sys.stderr)
        return 1
    changed = status.stdout.decode("utf-8", "replace").strip()
    if changed:
        print("problem: worktree not clean")
        for line in changed.splitlines():
            print(f"  {line}")
        return 1

    if not Path(spec_lock).is_file():
        print(f"problem: spec-lock check not found: {spec_lock}")
        return 1
    lock = subprocess.run(
        [sys.executable, "-I", spec_lock, "check", str(root), lock_file],
        capture_output=True,
        text=True,
    )
    if lock.returncode != 0:
        print("problem: the specification lock failed")
        print(lock.stdout.strip())
        return 1

    if not report.is_file():
        print(f"problem: no mutation report: {report}")
        return 1
    lines = report.read_text(encoding="utf-8", errors="replace").splitlines()
    killed = [line for line in lines if line.lower().startswith("killed:")]
    survived = [line for line in lines if line.lower().startswith("survived:")]
    if not killed:
        print("problem: the report has no killed mutation")
        return 1
    if survived:
        for line in survived:
            print(f"problem: {line}")
        return 1

    print("mutation worktree clean; specification locked; report has no survivors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
