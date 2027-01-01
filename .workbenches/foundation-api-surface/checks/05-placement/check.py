#!/usr/bin/env python3
"""Fail when test-only code appears in a crate's src/ directory.

The executable specification lives in tests/. The production service trait, its
domain types, and its implementation live in src/. A protocol trait, a protocol
driver, a DSL, a spec struct, and test values are test code.

This check scans src/ for the test markers. It does not scan tests/ for
production code; a test file may hold the production trait import.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

FORBIDDEN_IN_SRC = [
    (r"#\[scenario\]", "an executable specification scenario"),
    (r"#\[specification\]", "a specification macro"),
    (r"\bstruct\s+\w*ProtocolDriver\b", "a protocol driver"),
    (r"\btrait\s+\w*Protocol\b", "a protocol trait"),
    (r"\bfn\s+\w*is_signed_in\b", "test sign-in state"),
]


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: check.py <crate-directory>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1])
    src = root / "src"
    problems: list[str] = []

    if src.is_dir():
        for path in sorted(src.rglob("*.rs")):
            text = path.read_text(encoding="utf-8", errors="replace")
            for pattern, what in FORBIDDEN_IN_SRC:
                if re.search(pattern, text):
                    problems.append(f"{path}: {what} belongs in tests/, not src/")

    for problem in problems:
        print(problem)
    print(f"checked {src}; {len(problems)} problems")
    return 0 if not problems else 1


if __name__ == "__main__":
    raise SystemExit(main())
