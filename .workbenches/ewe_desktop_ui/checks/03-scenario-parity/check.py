#!/usr/bin/env python3
"""Check that every Gherkin scenario has a test with the same name.

The check reads each feature Markdown file. It compares the scenario names with
the Rust `#[scenario]` functions or the Python `test_*` functions in the same file.
It reports a scenario without a test and a test without a scenario.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

SCENARIO = re.compile(r"^\s*Scenario:\s*(.+)$", re.MULTILINE)
RUST_TEST = re.compile(r"#\[scenario\]\s*\n\s*pub fn ([a-z0-9_]+)\s*\(", re.MULTILINE)
EMPTY_SCENARIO = re.compile(
    r"#\[scenario\]\s*\n\s*pub fn ([a-z0-9_]+)\s*\([^)]*\)\s*\{\s*(?://[^\n]*\n\s*)*\}",
    re.MULTILINE,
)
PY_TEST = re.compile(r"^\s*def (test_[a-z0-9_]+)\s*\(", re.MULTILINE)
CAMEL = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
STOP = {
    "a", "an", "the", "of", "to", "for", "from", "and", "is", "as", "by",
    "with", "on", "in", "that", "it", "this", "be", "at", "or",
}


def stem(word: str) -> str:
    if len(word) > 4 and word.endswith("ies"):
        return word[:-3] + "y"
    if len(word) > 5 and word.endswith("ment"):
        return word[:-4]
    if len(word) > 4 and word.endswith("ing"):
        return word[:-3]
    if len(word) > 3 and word.endswith("ed"):
        return word[:-2]
    if len(word) > 3 and word.endswith("s") and not word.endswith("ss"):
        return word[:-1]
    return word


def tokens(name: str) -> set[str]:
    name = name.replace("'s", "").replace("'", "")
    name = CAMEL.sub(" ", name)
    parts = re.split(r"[^A-Za-z0-9]+", name.lower())
    return {stem(part) for part in parts if part and part not in STOP}


def similarity(left: set[str], right: set[str]) -> float:
    if not left or not right:
        return 0.0
    return len(left & right) / len(left | right)


def check_file(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    scenarios = [(m.group(1).strip(), tokens(m.group(1))) for m in SCENARIO.finditer(text)]
    tests = [(m.group(1), tokens(m.group(1))) for m in RUST_TEST.finditer(text)]
    if not tests:
        tests = [(m.group(1), tokens(m.group(1))) for m in PY_TEST.finditer(text)]
    problems: list[str] = []
    used: set[int] = set()
    for scenario, scenario_tokens in scenarios:
        best = None
        best_score = 0.0
        second_score = 0.0
        for index, (test, test_tokens) in enumerate(tests):
            if index in used:
                continue
            score = similarity(scenario_tokens, test_tokens)
            if score > best_score:
                best, second_score = index, best_score
                best_score = score
            elif score > second_score:
                second_score = score
        if best is None or best_score < 0.6:
            problems.append(f"{path}: scenario has no test: {scenario}")
        elif best_score == second_score:
            problems.append(f"{path}: scenario matches more than one test: {scenario}")
        elif best_score < 0.7:
            problems.append(
                f"{path}: scenario and test names differ too much: {scenario}"
            )
            used.add(best)
        else:
            used.add(best)
    for index, (test, _) in enumerate(tests):
        if index not in used:
            problems.append(f"{path}: test has no scenario: {test}")
    for match in EMPTY_SCENARIO.finditer(text):
        problems.append(f"{path}: scenario has no steps: {match.group(1)}")
    return problems


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: check.py <stories-directory>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1])
    files = sorted(root.rglob("*.md"))
    problems: list[str] = []
    checked = 0
    for path in files:
        if "features" not in path.parts and not SCENARIO.search(path.read_text(encoding="utf-8")):
            continue
        checked += 1
        problems.extend(check_file(path))
    for problem in problems:
        print(problem)
    print(f"checked {checked} feature files; {len(problems)} problems")
    return 0 if not problems else 1


if __name__ == "__main__":
    raise SystemExit(main())
