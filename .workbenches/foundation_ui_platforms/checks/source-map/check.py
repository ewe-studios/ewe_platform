#!/usr/bin/env python3
"""Check the workbench against the local GPUI Kit checkout."""

from __future__ import annotations

import argparse
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


WORKBENCH = Path(__file__).resolve().parents[2]
STORY_PATH = r"stories/\d{2}-[\w-]+/STORY\.md"
LINK = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
GROUP = re.compile(rf"^## \[[^\]]+\]\(({STORY_PATH})\)$", re.MULTILINE)
PANEL = re.compile(r"StoryContainer::panel::<(\w+)Story>")
BASE_MODULE = re.compile(r"^mod (\w+);$", re.MULTILINE)
STORY_EXPORT = re.compile(r"^pub use (\w+)::(\w+)Story;$", re.MULTILINE)
SCENARIO = re.compile(r"^Scenario: (.+)$")
STEP = re.compile(r"^(Given|When|Then|And|But)\s+\S")


def report_names(label: str, actual: list[str], expected: set[str], errors: list[str]) -> None:
    counts = Counter(actual)
    for issue, names in (
        ("duplicate", {name for name, count in counts.items() if count > 1}),
        ("missing", expected - counts.keys()),
        ("unknown", counts.keys() - expected),
    ):
        if names:
            errors.append(f"{label}: {issue}: {', '.join(sorted(names))}")


def read(path: Path, errors: list[str]) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        errors.append(f"{path}: {error}")
        return ""


def check_links(path: Path, text: str, errors: list[str]) -> None:
    sections = text.split("```")
    if len(sections) % 2 == 0:
        errors.append(f"{path}: unbalanced code fence")
    for section in sections[::2]:
        for target in LINK.findall(section):
            url = urlsplit(target.strip("<>"))
            if url.scheme or url.netloc:
                continue
            local = Path(unquote(url.path))
            if local.is_absolute():
                errors.append(f"{path}: use a relative link for {target}")
            elif url.path and not (path.parent / local).exists():
                errors.append(f"{path}: missing link target {target}")


def check_feature(path: Path, text: str, errors: list[str]) -> int:
    blocks = re.findall(r"^```gherkin\n(.*?)^```$", text, re.MULTILINE | re.DOTALL)
    if len(blocks) != 1:
        errors.append(f"{path}: expected one Gherkin block")
        return 0
    lines = [line.strip() for line in blocks[0].splitlines() if line.strip()]
    if not lines or not re.fullmatch(r"Feature: \S.*", lines[0]):
        errors.append(f"{path}: expected a named Feature")
        return 0

    scenarios: dict[str, list[str]] = {}
    steps: list[str] | None = None
    for line in lines[1:]:
        scenario = SCENARIO.fullmatch(line)
        step = STEP.match(line)
        if scenario:
            name = scenario[1]
            if name in scenarios:
                errors.append(f"{path}: duplicate scenario {name}")
            steps = []
            scenarios[name] = steps
        elif step and steps is not None and (steps or step[1] == "Given"):
            if step[1] in {"Given", "When", "Then"}:
                steps.append(step[1][0])
        else:
            errors.append(f"{path}: unexpected Gherkin line {line}")
    for name, steps in scenarios.items():
        if not re.fullmatch(r"G+(?:W+T+)+", "".join(steps)):
            errors.append(f"{path}: scenario needs Given, When and Then in order: {name}")
    return len(scenarios)


def check_kit(kit: Path, workbench: str, errors: list[str]) -> tuple[list[str], list[str]]:
    revision = re.search(r"Use revision `([0-9a-f]{40})`", workbench)
    head = subprocess.run(
        ["git", "-C", str(kit), "rev-parse", "HEAD"], capture_output=True, text=True
    )
    if revision is None or head.returncode != 0 or head.stdout.strip() != revision[1]:
        errors.append(f"{kit}: expected the Kit revision in WORKBENCH.md")

    story = kit / "crates/story/src"
    base = kit / "crates/base/examples/showcase/components"
    panels = PANEL.findall(read(story / "gallery.rs", errors))
    examples = BASE_MODULE.findall(read(base / "mod.rs", errors))
    exports = {name: module for module, name in STORY_EXPORT.findall(read(story / "stories/mod.rs", errors))}
    report_names("Kit story registry", panels, set(exports), errors)
    report_names("Kit Base registry", examples, {path.stem for path in base.glob("*.rs")} - {"mod"}, errors)

    for name in sorted(set(panels) & exports.keys()):
        module = story / "stories" / exports[name]
        sources = [module.with_suffix(".rs"), *module.rglob("*.rs")]
        definition = re.compile(rf"\bstruct {re.escape(name)}Story\b")
        if not any(definition.search(read(path, errors)) for path in sources if path.is_file()):
            errors.append(f"{module}: missing definition of {name}Story")
    return panels, examples


def check_map(text: str, stories: set[str], panels: list[str], examples: list[str], errors: list[str]) -> None:
    groups = GROUP.split(text)[1:]
    report_names("source map stories", groups[::2], stories, errors)
    for label, expected in (("Story panels", panels), ("Base examples", examples)):
        names: list[str] = []
        for story, body in zip(groups[::2], groups[1::2]):
            entries = re.findall(rf"^- {label} include (\w+(?:, \w+)*)\.$", body, re.MULTILINE)
            if len(entries) != 1:
                errors.append(f"source map: expected one {label} list for {story}")
            for entry in entries:
                names.extend(entry.split(", "))
        report_names(f"source map {label}", names, set(expected), errors)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kit", type=Path, help="path to the local GPUI Kit checkout")
    args = parser.parse_args()
    errors: list[str] = []
    docs = {path: read(path, errors) for path in sorted(WORKBENCH.rglob("*.md"))}
    for name in ("WORKBENCH.md", "GOAL.md", "RELEASE.md", "source-map.md", "learnings.md", "progress.md"):
        if not docs.get(WORKBENCH / name):
            errors.append(f"missing or empty workbench document: {name}")
    for path, text in docs.items():
        check_links(path, text, errors)

    story_dirs = sorted(WORKBENCH.glob("stories/[0-9][0-9]-*/"))
    stories = {str((path / "STORY.md").relative_to(WORKBENCH)) for path in story_dirs}
    if len(stories) != 8:
        errors.append(f"expected 8 stories, found {len(stories)}")
    workbench = docs.get(WORKBENCH / "WORKBENCH.md", "")
    report_names("workbench story links", re.findall(rf"\]\(({STORY_PATH})\)", workbench), stories, errors)

    scenarios = 0
    for story in story_dirs:
        path = story / "STORY.md"
        text = docs.get(path, "")
        if not text.strip():
            errors.append(f"{path}: missing or empty story")
        features = sorted((story / "features").glob("*.md"))
        plans = sorted((story / "plans").glob("*.md"))
        if not features or {p.stem for p in features} != {p.stem for p in plans}:
            errors.append(f"{story}: each feature needs a plan with the same file name")
        for document in [*features, *plans]:
            if str(document.relative_to(story)) not in LINK.findall(text):
                errors.append(f"{path}: missing link to {document.relative_to(story)}")
            if not docs[document].strip():
                errors.append(f"{document}: empty document")
        count = sum(check_feature(feature, docs[feature], errors) for feature in features)
        minimum = 4 if story.name.startswith("01-") else 3
        if count < minimum:
            errors.append(f"{story}: expected at least {minimum} scenarios, found {count}")
        scenarios += count

    panels, examples = check_kit(args.kit, workbench, errors)
    check_map(docs.get(WORKBENCH / "source-map.md", ""), stories, panels, examples, errors)
    for error in errors:
        print(error, file=sys.stderr)
    print(
        f"Checked {len(stories)} stories, {scenarios} scenarios, {len(panels)} Kit panels, "
        f"{len(examples)} Base examples, and links in {len(docs)} documents. Problems: {len(errors)}."
    )
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
