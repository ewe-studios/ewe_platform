#!/usr/bin/env python3
"""Fail when the test suite hides a gap.

Scans code for skipped tests and commented-out tests. Scans continuous
integration (CI) workflows for test filters and continue-on-error.

A test suite that hides a failing test is worse than a red build. A known gap
uses a strict expected-failure marker that runs every build. It does not use a
skip.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

CODE_SUFFIXES = {".rs", ".py", ".ts", ".tsx", ".js", ".jsx", ".feature"}

CODE_PATTERNS = [
    (re.compile(r"#\[ignore"), "an ignored Rust test"),
    (re.compile(r"@pytest\.mark\.skip|pytest\.skip\("), "a skipped pytest test"),
    (
        re.compile(r"@pytest\.mark\.xfail(?!\([^)]*\bstrict\s*=\s*True\b)"),
        "a non-strict expected failure",
    ),
    (re.compile(r"@unittest\.skip\b"), "a skipped unittest test"),
    (re.compile(r"\b(describe|context|suite)\.skip\("), "a skipped test"),
    (
        re.compile(r"@Ignore\b|\bxit\(|\bit\.skip\(|\btest\.skip\(|\bxit\b"),
        "a skipped test",
    ),
    (re.compile(r"^\s*//\s*#?\[test\]", re.MULTILINE), "a commented-out Rust test"),
    (
        re.compile(r"^\s*//\s*(async\s+)?fn\s+test_", re.MULTILINE),
        "a commented-out Rust test",
    ),
    (
        re.compile(r"^\s*//\s*(it|test|describe)\(", re.MULTILINE),
        "a commented-out test",
    ),
    (
        re.compile(r"^\s*#\s*def\s+test_", re.MULTILINE),
        "a commented-out Python test",
    ),
]

TEST_ONLY_PATTERNS = [
    (
        re.compile(r"let\s+_\s*=\s*[A-Za-z_][A-Za-z0-9_]*\."),
        "a discarded result in a test",
    ),
]

CI_PATTERN = re.compile(
    r"continue-on-error:\s*true|--skip\b|--ignore=|-k\s+[\"']not"
)

SKIP_DIRECTORIES = {
    ".git",
    ".agents",
    ".workbenches",
    "target",
    "node_modules",
    "vendor",
    ".venv",
    "dist",
    "build",
}


def scan(path: Path, patterns: list[tuple[re.Pattern[str], str]]) -> list[str]:
    problems = []
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return [f"{path}: cannot read"]
    for number, line in enumerate(lines, 1):
        for pattern, what in patterns:
            if pattern.search(line):
                problems.append(f"{path}:{number}: {what}")
    return problems


def main(argv: list[str]) -> int:
    root = Path(argv[1]) if len(argv) > 1 else Path(".")
    if not root.is_dir():
        print(f"usage: check.py <repository>", file=sys.stderr)
        return 2

    problems: list[str] = []
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if any(part in SKIP_DIRECTORIES for part in path.parts):
            continue
        if path.suffix in CODE_SUFFIXES:
            patterns = list(CODE_PATTERNS)
            if "tests" in path.parts:
                patterns.extend(TEST_ONLY_PATTERNS)
            problems.extend(scan(path, patterns))
        elif path.suffix in {".yml", ".yaml"} and ".github" in path.parts:
            problems.extend(scan(path, [(CI_PATTERN, "a CI test exclusion")]))

    if problems:
        for problem in problems:
            print(f"problem: {problem}")
        return 1
    print("releasability: 0 problems")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
