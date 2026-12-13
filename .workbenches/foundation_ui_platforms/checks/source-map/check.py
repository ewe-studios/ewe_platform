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
MODULE = re.compile(r"^(?:pub(?:\([\w: ]+\))? )?mod (\w+);$", re.MULTILINE)
STORY_EXPORT = re.compile(r"^pub use (\w+)::(\w+)Story;$", re.MULTILINE)
SCENARIO = re.compile(r"^Scenario: (.+)$")
STEP = re.compile(r"^(Given|When|Then|And|But)\s+\S")
LAYERS = {"Base": 81, "Component": 86, "Panel": 83, "Example": 45}
DELIVERY_HEADER = ["Layer", "Module", "Deliverable", "Source", "Behavior", "Rule", "Validation"]
SOURCE_ANCHOR = re.compile(r"`((?:[\w-]+/)+[\w-]+\.rs)#L([1-9][0-9]*)`")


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


def module_sources(folder: Path, module: str) -> set[Path]:
    directory = folder / module
    sources = {path for path in directory.rglob("*.rs") if path.is_file()}
    file = directory.with_suffix(".rs")
    if file.is_file():
        sources.add(file)
    return sources


def check_kit(kit: Path, workbench: str, errors: list[str]) -> dict[str, dict[str, set[Path]]]:
    revision = re.search(r"Use revision `([0-9a-f]{40})`", workbench)
    head = subprocess.run(
        ["git", "-C", str(kit), "rev-parse", "HEAD"], capture_output=True, text=True
    )
    if revision is None or head.returncode != 0 or head.stdout.strip() != revision[1]:
        errors.append(f"{kit}: expected the Kit revision in WORKBENCH.md")

    story = kit / "crates/story/src"
    base = kit / "crates/base/examples/showcase/components"
    panels = PANEL.findall(read(story / "gallery.rs", errors))
    examples = MODULE.findall(read(base / "mod.rs", errors))
    exports = {name: module for module, name in STORY_EXPORT.findall(read(story / "stories/mod.rs", errors))}
    report_names("Kit story registry", panels, set(exports), errors)
    report_names("Kit Base registry", examples, {path.stem for path in base.glob("*.rs")} - {"mod"}, errors)

    inventories: dict[str, dict[str, set[Path]]] = {layer: {} for layer in LAYERS}
    for layer in ("Base", "Component"):
        folder = kit / "crates" / layer.lower() / "src"
        names = MODULE.findall(read(folder / "lib.rs", errors))
        report_names(f"Kit {layer} declarations", names, set(names), errors)
        for name in names:
            sources = module_sources(folder, name)
            if not {folder / f"{name}.rs", folder / name / "mod.rs"} & sources:
                errors.append(f"{folder}: missing entry file for {name}")
            inventories[layer][name] = sources

    for name in sorted(set(panels) & exports.keys()):
        sources = module_sources(story / "stories", exports[name])
        definition = re.compile(rf"\bstruct {re.escape(name)}Story\b")
        definitions = {path for path in sorted(sources) if definition.search(read(path, errors))}
        if not definitions:
            errors.append(f"{story / 'stories' / exports[name]}: missing definition of {name}Story")
        inventories["Panel"][name] = definitions
    inventories["Example"] = {name: {base / f"{name}.rs"} for name in examples}
    for layer, count in LAYERS.items():
        if len(inventories[layer]) != count:
            errors.append(f"Kit {layer}: expected {count} names, found {len(inventories[layer])}")
    return inventories


def check_map(
    text: str,
    stories: set[str],
    inventories: dict[str, dict[str, set[Path]]],
    errors: list[str],
) -> dict[str, dict[str, set[str]]]:
    groups = GROUP.split(text)[1:]
    report_names("source map stories", groups[::2], stories, errors)
    owners: dict[str, dict[str, set[str]]] = {story: {} for story in stories}
    lists = {
        "Base": ("Base modules", r"`(\w+)`"),
        "Component": ("Component modules", r"`(\w+)`"),
        "Panel": ("Story panels", r"(\w+)"),
        "Example": ("Base examples", r"(\w+)"),
    }
    for story, body in zip(groups[::2], groups[1::2]):
        delivery = str(Path(story).with_name("delivery.md"))
        if LINK.findall(body).count(delivery) != 1:
            errors.append(f"source map: expected one link to {delivery} in {story}")
    for layer, (label, name_pattern) in lists.items():
        names: list[str] = []
        for story, body in zip(groups[::2], groups[1::2]):
            entries = re.findall(rf"^- {label} include (.+)\.$", body, re.MULTILINE)
            if len(entries) != 1:
                errors.append(f"source map: expected one {label} list for {story}")
            for entry in entries:
                story_names = []
                for item in entry.split(", "):
                    match = re.fullmatch(name_pattern, item)
                    if match is None:
                        errors.append(f"source map: invalid {layer} name {item} for {story}")
                    else:
                        story_names.append(match[1])
                names.extend(story_names)
                if story in owners:
                    owners[story].setdefault(layer, set()).update(story_names)
        report_names(f"source map {label}", names, set(inventories[layer]), errors)
    return owners


def check_delivery(
    path: Path,
    text: str,
    kit: Path,
    inventories: dict[str, dict[str, set[Path]]],
    expected: dict[str, set[str]],
    errors: list[str],
) -> None:
    names: dict[str, list[str]] = {layer: [] for layer in LAYERS}
    in_table = False
    needs_separator = False
    for line_number, line in enumerate(text.splitlines(), start=1):
        label = f"{path}:{line_number}"
        line = line.strip()
        fields = []
        if line.startswith("|") and line.endswith("|"):
            fields = [field.strip() for field in line[1:-1].split("|")]
        if needs_separator:
            needs_separator = False
            if len(fields) == len(DELIVERY_HEADER) and all(re.fullmatch(r"---+", field) for field in fields):
                continue
            errors.append(f"{label}: expected delivery table separator")
        if fields == DELIVERY_HEADER:
            in_table = needs_separator = True
            continue
        if not line.startswith("|"):
            in_table = False
            continue
        if not in_table:
            if fields and fields[0] in LAYERS:
                errors.append(f"{label}: delivery row outside a delivery table")
            continue
        if len(fields) != len(DELIVERY_HEADER) or not all(fields):
            errors.append(f"{label}: expected seven nonempty delivery fields")
            continue
        layer, module, _, anchor, *_ = fields
        name = re.fullmatch(r"`(\w+)`", module)
        if layer not in LAYERS or name is None:
            errors.append(f"{label}: invalid delivery layer or module name: {layer} {module}")
            continue
        names[layer].append(name[1])
        source = SOURCE_ANCHOR.fullmatch(anchor)
        allowed = inventories[layer].get(name[1], set())
        if source is None or kit / source[1] not in allowed:
            errors.append(f"{label}: invalid source for {layer} {module}: {anchor}")
            continue
        lines = read(kit / source[1], errors).splitlines()
        if len(source[2]) > len(str(len(lines))) or int(source[2]) > len(lines):
            errors.append(f"{label}: source line does not exist: {anchor}")
        elif not lines[int(source[2]) - 1].strip():
            errors.append(f"{label}: source line is empty: {anchor}")

    if needs_separator:
        errors.append(f"{path}: expected delivery table separator")
    for layer, actual in names.items():
        report_names(f"{path} {layer}", actual, expected.get(layer, set()), errors)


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
        if LINK.findall(text).count("delivery.md") != 1:
            errors.append(f"{path}: expected one link to delivery.md")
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

    deliveries = {str(Path(story).with_name("delivery.md")) for story in stories}
    source_map = docs.get(WORKBENCH / "source-map.md", "")
    for label, text in (("workbench", workbench), ("source map", source_map)):
        links = [target for target in LINK.findall(text) if target.endswith("/delivery.md")]
        report_names(f"{label} delivery links", links, deliveries, errors)

    inventories = check_kit(args.kit, workbench, errors)
    owners = check_map(source_map, stories, inventories, errors)
    for story, expected in sorted(owners.items()):
        delivery = WORKBENCH / Path(story).with_name("delivery.md")
        check_delivery(delivery, docs.get(delivery, ""), args.kit, inventories, expected, errors)
    for error in errors:
        print(error, file=sys.stderr)
    totals = ", ".join(f"{len(names)} {layer}" for layer, names in inventories.items())
    print(
        f"Checked {len(stories)} stories and delivery lists, {scenarios} scenarios, "
        f"Kit inventories ({totals}), and links in {len(docs)} documents. Problems: {len(errors)}."
    )
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
