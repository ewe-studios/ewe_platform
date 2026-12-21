#!/usr/bin/env python3
"""Check that every local Markdown link resolves and every fence is balanced."""

from __future__ import annotations

import re
import sys
from pathlib import Path

LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")


def check_file(path: Path) -> list[str]:
    problems: list[str] = []
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        return [f"{path}: cannot read: {error}"]
    if text.count("```") % 2:
        problems.append(f"{path}: unbalanced code fence")
    for match in LINK.finditer(text):
        target = match.group(1).split("#", 1)[0]
        if not target or target.startswith(("http://", "https://", "mailto:")):
            continue
        resolved = (path.parent / target).resolve()
        if not resolved.exists():
            problems.append(f"{path}: missing link target {target}")
    return problems


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: check.py <directory>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1])
    files = sorted(root.rglob("*.md"))
    problems: list[str] = []
    for path in files:
        problems.extend(check_file(path))
    for problem in problems:
        print(problem)
    print(f"checked {len(files)} files; {len(problems)} problems")
    return 0 if not problems else 1


if __name__ == "__main__":
    raise SystemExit(main())
