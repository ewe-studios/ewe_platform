#!/usr/bin/env python3
"""Check component story records against the task and the local Kit checkout."""

from __future__ import annotations

import argparse
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[2]
TASK = ROOT / "tasks/01-component-stories/task.md"
KIT = Path("/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit")
FEATURES = {"01-base.md", "02-styled-component.md", "03-story.md"}
RESEARCH = "research/01-source.md"
CHECK = "checks/01-coverage/check.md"
MODULE = re.compile(r"^(?:pub(?:\([\w: ]+\))? )?mod (\w+)(?:;|\s*\{)", re.M)
PANEL = re.compile(r"^\s*StoryContainer::panel::<(\w+)Story>", re.M)
ROW = re.compile(r"\| (Base|Component|Example|Gallery) \| `(\w+)` \| "
                 r"\[([^\]]+)\]\(stories/([\w-]+)/STORY\.md\) \|")
LINK = re.compile(r"\[[^\]\n]*\]\((<[^>]+>|[^)\n]*)\)")


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def compare(label, actual, expected, errors):
    counts = Counter(actual)
    for reason, names in (
        ("duplicate", {name for name, count in counts.items() if count > 1}),
        ("missing", expected - counts.keys()),
        ("unexpected", counts.keys() - expected),
    ):
        if names:
            errors.append(f"{label}: {reason} {', '.join(sorted(names))}")


def inventory(kit, revision, errors):
    head = subprocess.run(["git", "-C", str(kit), "rev-parse", "HEAD"],
                          text=True, capture_output=True)
    if head.returncode or head.stdout.strip() != revision:
        errors.append(f"{kit}: expected revision {revision}. {head.stderr.strip()}")
    crates = kit / "crates"
    sources = {
        "Base": MODULE.findall(read(crates / "base/src/lib.rs")),
        "Component": MODULE.findall(read(crates / "component/src/lib.rs")),
        "Example": MODULE.findall(read(crates / "base/examples/showcase/components/mod.rs")),
        "Gallery": PANEL.findall(read(crates / "story/src/gallery.rs")),
    }
    for layer, names in sources.items():
        if not names:
            errors.append(f"Kit: no {layer} entries")
        compare(f"Kit {layer}", names, set(names), errors)
    return sources


def local_links(path, body, errors):
    targets = set()
    sections = body.split("```")
    if len(sections) % 2 == 0:
        errors.append(f"{path.relative_to(ROOT)}: unclosed code fence")
    for section in sections[::2]:
        for raw in LINK.findall(section):
            url = urlsplit(raw.strip("<>"))
            if url.scheme or url.netloc:
                continue
            if not url.path and url.fragment:
                continue
            target = Path(unquote(url.path))
            if not url.path or target.is_absolute() or not (path.parent / target).exists():
                errors.append(f"{path.relative_to(ROOT)}: invalid local link {raw}")
            targets.add(str(target))
    return targets


def check_map(assignments, sources, errors):
    path = ROOT / "source-map.md"
    body = read(path)
    local_links(path, body, errors)
    mapped = {layer: [] for layer in sources}
    for number, line in enumerate(body.splitlines(), 1):
        match = ROW.fullmatch(line.strip())
        if not match:
            if re.match(r"\s*\|\s*(Base|Component|Example|Gallery)\s*\|", line):
                errors.append(f"source-map.md:{number}: malformed assignment")
            continue
        layer, key, label, folder = match.groups()
        mapped[layer].append(key)
        if assignments.get(folder) != label or (layer == "Gallery" and key != label):
            errors.append(f"source-map.md:{number}: wrong owner for {layer} {key}: {label} in {folder}")
    for layer, names in mapped.items():
        compare(f"source-map.md {layer}", names, set(sources[layer]), errors)


def check_feature(path, body, errors):
    blocks = re.findall(r"^```gherkin[ \t]*\n(.*?)^```[ \t]*$", body, re.M | re.S | re.I)
    scenario_heading = r"^[ \t]*Scenario(?: Outline)?:"
    step_pattern = r"^[ \t]*(Given|When|Then)[ \t]+\S"
    background_pattern = r"^[ \t]*Background:[^\n]*\n(.*)"
    rules = 0
    for block in blocks:
        parts = re.split(r"^[ \t]*Rule:[ \t]+\S.*$", block, flags=re.M)
        rules += len(parts) - 1
        if re.search(scenario_heading, parts[0], re.M):
            errors.append(f"{path}: scenario before a named Rule")
        feature_background = re.search(background_pattern, parts[0], re.M | re.S)
        for rule in parts[1:]:
            scenarios = re.split(scenario_heading + r"[ \t]+(\S.*)$", rule, flags=re.M)
            if len(scenarios) == 1:
                errors.append(f"{path}: Rule needs a named Scenario")
            rule_background = re.search(background_pattern, scenarios[0], re.M | re.S)
            setup = [
                word for background in (feature_background, rule_background) if background
                for word in re.findall(step_pattern, background[1], re.M)
            ]
            for title, steps in zip(scenarios[1::2], scenarios[2::2]):
                words = re.findall(step_pattern, steps, re.M)
                # An initial observation can verify setup before the first action.
                order = "".join(word[0] for word in setup + words)
                if "When" not in words or not re.fullmatch(r"G+T*(W+T+)+", order):
                    errors.append(f"{path}: {title} needs Given, When and Then in order")
    if not rules:
        errors.append(f"{path}: expected a named Rule in a Gherkin block")


def check_research(folder, body, kit, revision, errors):
    prefix = f"https://github.com/longbridge/gpui-kit/blob/{revision}/"
    sources = [urlsplit(link) for link in LINK.findall(body) if "/gpui-kit/blob/" in link]
    if not sources:
        errors.append(f"{folder}/{RESEARCH}: expected a Kit source link at {revision}")
    for source in sources:
        if not source.geturl().startswith(prefix):
            errors.append(f"{folder}/{RESEARCH}: expected a Kit source at {revision}: {source.path}")
            continue
        relative = Path(unquote(source.path.split(f"/{revision}/", 1)[1]))
        if relative.is_absolute() or ".." in relative.parts or not (kit / relative).is_file():
            errors.append(f"{folder}/{RESEARCH}: missing Kit source {relative}")


def check_story(folder, name, gallery, kit, revision, errors):
    story = ROOT / "stories" / folder
    if not story.is_dir():
        errors.append(f"missing story folder: {folder}")
        return
    required = {RESEARCH, CHECK}
    for subdir in ("features", "plans"):
        compare(f"{folder}/{subdir}", [p.name for p in (story / subdir).glob("*.md")], FEATURES, errors)
        required.update(f"{subdir}/{file}" for file in FEATURES)
    docs = {}
    for path in sorted(story.rglob("*.md")):
        key = str(path.relative_to(story))
        body = docs[key] = read(path)
        links = local_links(path, body, errors)
        if key == "STORY.md":
            for target in sorted(required - links):
                errors.append(f"{folder}/STORY.md: missing link to {target}")
        if path.parent == story / "features":
            check_feature(path.relative_to(ROOT), body, errors)
    for key in sorted(required | {"STORY.md"}):
        if not docs.get(key, "").strip():
            errors.append(f"{folder}/{key}: missing or empty")
    if name in gallery and not re.search(rf"\b{name}Story\b", docs.get("features/03-story.md", "")):
        errors.append(f"{folder}/features/03-story.md: missing {name}Story")
    check_research(folder, docs.get(RESEARCH, ""), kit, revision, errors)
    command = f"python3 -B checks/story-coverage/check.py --story {folder}"
    check = docs.get(CHECK, "")
    if "during-writing" not in check or command not in check:
        errors.append(f"{folder}/{CHECK}: expected during-writing and {command}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--story", help="check one assigned folder, for example 02-button")
    parser.add_argument("--kit", type=Path, default=KIT, help="local Kit checkout")
    args = parser.parse_args()
    errors = []
    task = read(TASK)
    pin = re.search(r"Kit revision `([0-9a-f]{40})`", task)
    entries = re.findall(r"^(\d{2,}-[a-z0-9-]+) (\w+)$", task, re.M)
    if not pin or not entries:
        raise ValueError(f"{TASK}: missing Kit revision or story assignments")
    assignments = dict(entries)
    numbers = [folder.split("-")[0] for folder, _ in entries]
    compare("assignment numbers", numbers, {f"{i:02d}" for i in range(2, len(entries) + 2)}, errors)
    names = [name for _, name in entries]
    compare("assignment names", names, set(names), errors)
    if args.story is not None and args.story not in assignments:
        parser.error(f"unknown component story: {args.story}")
    sources = inventory(args.kit, pin[1], errors)
    gallery = set(sources["Gallery"])
    for name in sorted(gallery - set(names)):
        errors.append(f"missing assignment for {name}Story")
    if args.story:
        selected = [args.story]
    else:
        selected = list(assignments)
        for path in sorted((ROOT / "stories").iterdir()):
            if path.is_dir() and path.name not in assignments and path.name != "01-read-in-my-language":
                errors.append(f"unassigned story directory: {path.name}")
        check_map(assignments, sources, errors)
    for folder in selected:
        check_story(folder, assignments[folder], gallery, args.kit, pin[1], errors)
    for error in errors:
        print(error, file=sys.stderr)
    totals = ", ".join(f"{len(items)} {layer}" for layer, items in sources.items())
    print(f"Checked {len(selected)} of {len(entries)} component stories. Kit: {totals}. Problems: {len(errors)}.")
    return int(bool(errors))


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError) as error:
        sys.exit(str(error))
