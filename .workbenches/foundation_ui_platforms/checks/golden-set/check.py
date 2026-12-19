"""Check the contents and lock membership of the component golden set."""

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import sys

from gherkin.errors import CompositeParserException
from gherkin.parser import Parser
from gherkin.pickles.compiler import Compiler

WORKBENCH = Path(".workbenches/foundation_ui_platforms")
REPO = Path(__file__).resolve().parents[4]
FEATURES = ("01-base.md", "02-styled-component.md", "03-story.md")
GALLERY = "features/03-story.md"
GALLERY_ANCHOR = "#scenarios"
INVENTORIES = ("design/explorer-review/images.tsv", "checks/visual-reference/assets.tsv")
LINK = re.compile(r"\[([^\]]+)\]\(([^)]+)\)")


def compare(label, expected, actual, problems):
    for item in sorted(expected - actual):
        problems.append(f"{label}: missing {item}")
    for item in sorted(actual - expected):
        problems.append(f"{label}: unexpected {item}")


def read_index(bench, stories, problems):
    """Check each numbered row and collect its direct gallery case count."""
    index = (bench / "golden-set.md").read_text(encoding="utf-8")
    rows = []
    for line in index.splitlines():
        if re.match(r"^\|\s*\d", line):
            cells = [cell.strip() for cell in line.split("|")[1:-1]]
            if len(cells) != 7 or not cells[0].isdigit():
                problems.append(f"Malformed component index row: {line}")
                continue
            rows.append(cells)
    compare("Index story numbers", set(stories), {int(row[0]) for row in rows}, problems)
    if len(rows) != 118:
        problems.append(f"Expected 118 index rows, found {len(rows)}.")
    for number, count in Counter(int(row[0]) for row in rows).items():
        if count > 1:
            problems.append(f"Duplicate index row for story {number}.")
    counts = {}
    for number, story_link, *cells in rows:
        story = stories.get(int(number))
        if story is None:
            continue
        paths = [story / "STORY.md", *(story / "features" / name for name in FEATURES)]
        for cell, path in zip([story_link, *cells[:3]], paths):
            link = LINK.fullmatch(cell)
            if not link or link[2] != path.as_posix():
                problems.append(f"Index story {number}: expected link to {path}.")
        page = cells[3]
        link = LINK.fullmatch(page)
        if link and link[1].isdigit():
            path = story / GALLERY
            target = path.as_posix() + GALLERY_ANCHOR
            if link[2] != target:
                problems.append(f"Index story {number}: expected gallery link to {target}.")
            counts[path] = int(link[1])
        elif not LINK.search(page):
            problems.append(f"Index story {number}: expected a gallery count or shared page link.")
    return counts


def compile_cases(path, problems, source=None):
    """Check each expanded example for a unique name and ordered steps."""
    try:
        document = Parser().parse(path.read_text(encoding="utf-8") if source is None else source)
    except (OSError, CompositeParserException) as error:
        problems.append(f"{path}: {error}")
        return 0
    if not document.get("feature", {}).get("name", "").strip():
        problems.append(f"{path}: missing feature name.")
        return 0
    document["uri"] = str(path)
    cases = Compiler().compile(document)
    if not cases:
        problems.append(f"{path}: no compiled cases.")
    children = document["feature"]["children"]
    scenarios = [child["scenario"] for child in children if "scenario" in child]
    for child in children:
        if "rule" in child:
            scenarios.extend(item["scenario"] for item in child["rule"]["children"]
                             if "scenario" in item)
    for name, count in Counter(scenario["name"].strip() for scenario in scenarios).items():
        if not name:
            problems.append(f"{path}: missing scenario name.")
        elif count > 1:
            problems.append(f"{path}: duplicate scenario name: {name}")

    titles = {scenario["id"]: scenario["name"] for scenario in scenarios}
    examples = {}
    for case in cases:
        name = case["name"].strip()
        scenario_id = case["astNodeIds"][0]
        # The compiler adds identifiers to steps. Compare only their content.
        signature = json.dumps([
            (step["type"], step["text"], step.get("argument")) for step in case["steps"]
        ], sort_keys=True)
        previous = examples.setdefault(name, {})
        if not name:
            problems.append(f"{path}: missing example name.")
        elif previous and (
            scenario_id not in previous
            or re.search(r"<[^>]+>", titles[scenario_id])
            or signature in previous[scenario_id]
        ):
            problems.append(f"{path}: duplicate example name or content: {name}")
        previous.setdefault(scenario_id, set()).add(signature)

        steps = "".join(step["type"][0] for step in case["steps"])
        if not re.fullmatch(r"C+O*(?:A+O+)+", steps):
            problems.append(f"{path}: {name}: expected setup, action and observable outcome.")
    return len(cases)


def case_blocks(path, source, kind, problems):
    """Extract the fenced Gherkin documents from marked feature sections."""
    marker = re.compile(rf"^<!-- {kind}-cases-(start|end) -->[ \t]*$", re.M)
    fence = re.compile(r"\s*```gherkin[ \t]*\n(.*?)^```[ \t]*\s*", re.M | re.S)
    opened = None
    blocks = []
    for match in marker.finditer(source):
        if match[1] == "start":
            if opened is not None:
                problems.append(f"{path}: nested {kind} case markers.")
            opened = match.end()
            continue
        if opened is None:
            problems.append(f"{path}: {kind} case end marker has no start.")
            continue
        block = fence.fullmatch(source[opened:match.start()])
        if block and not re.search(r"^```", block[1], re.M):
            blocks.append(block[1])
        else:
            problems.append(f"{path}: expected fenced Gherkin in {kind} case block.")
        opened = None
    if opened is not None:
        problems.append(f"{path}: {kind} case start marker has no end.")
    return blocks


def check_gallery(bench, assigned, counts, problems):
    compare("Gallery index", assigned, set(counts), problems)
    found = {}
    for record in (bench / "stories").glob("*/features/*.md"):
        path = record.relative_to(bench)
        source = record.read_text(encoding="utf-8")
        blocks = case_blocks(path, source, "gallery", problems)
        if not blocks:
            continue
        found[path] = blocks
        if len(blocks) != 1:
            problems.append(f"{path}: expected one gallery case block.")
        headings = list(re.finditer(r"^(#{1,6}) (.+)$", source, re.M))
        scenario_sections = [heading for heading in headings if heading[2] == "Scenarios"]
        first_block = source.index("<!-- gallery-cases-start -->")
        previous = [heading for heading in headings if heading.start() < first_block]
        if len(scenario_sections) != 1 or not previous or previous[-1] != scenario_sections[0]:
            problems.append(f"{path}: gallery cases must be in the Scenarios section.")
    compare("Gallery records", assigned, set(found), problems)
    total = 0
    for path, expected in sorted(counts.items()):
        actual = sum(compile_cases(bench / path, problems, block)
                     for block in found.get(path, []))
        total += actual
        if actual != expected:
            problems.append(f"{path}: index lists {expected} cases, found {actual}.")
    return total


def check_supplemental(bench, problems):
    total = 0
    for record in sorted((bench / "stories").glob("*/features/*.md")):
        blocks = case_blocks(record, record.read_text(encoding="utf-8"), "supplemental", problems)
        total += sum(compile_cases(record, problems, block) for block in blocks)
    return total


def check_legacy_cases(bench, problems):
    checks = [bench / "checks", *(bench / "stories").glob("*/checks")]
    for folder in checks:
        for path in sorted(folder.rglob("*.feature")):
            problems.append(f"Move legacy Gherkin file into a feature record: {path.relative_to(bench)}.")


def golden_set(bench, problems):
    """Validate the inventory and return paths relative to the repository."""
    stories = {}
    for directory in sorted((bench / "stories").glob("[0-9]*-*")):
        number = int(directory.name.split("-", 1)[0])
        if not directory.is_dir() or number == 1:
            continue
        if number in stories:
            problems.append(f"Duplicate component story number {number}: {directory.name}")
        stories[number] = directory.relative_to(bench)
    compare("Component story numbers", set(range(2, 120)), set(stories), problems)

    counts = read_index(bench, stories, problems)
    source = (bench / "source-map.md").read_text(encoding="utf-8")
    pages = re.findall(r"^\| Gallery \| `([^`]+)` \| .*?stories/([^/]+)/", source, re.M)
    if len(pages) != 84 or any(len(set(column)) != 84 for column in zip(*pages)):
        problems.append("Source map must list 84 distinct pages and story folders.")
    assigned = {Path("stories") / folder / GALLERY for _, folder in pages}
    total = check_gallery(bench, assigned, counts, problems)
    if total != 2035:
        problems.append(f"Expected 2035 gallery cases, found {total}.")
    supplemental = check_supplemental(bench, problems)
    if supplemental != 33:
        problems.append(f"Expected 33 supplemental cases, found {supplemental}.")
    check_legacy_cases(bench, problems)

    members = {Path(path) for path in INVENTORIES}
    for story in stories.values():
        if not (bench / story / "STORY.md").is_file():
            problems.append(f"Missing {story / 'STORY.md'}.")
        expected = {story / "features" / name for name in FEATURES}
        actual = {path.relative_to(bench) for path in (bench / story / "features").glob("*.md")}
        compare("Feature records", expected, actual, problems)
        members.add(story / "STORY.md")
        members.update(expected)
        members.add(story / "checks/02-visual-reference/references.tsv")
    for path in sorted(members):
        if not (bench / path).is_file():
            problems.append(f"Missing golden set file: {path}")
    if len(members) != 592:
        problems.append(f"Expected 592 lock paths, found {len(members)}.")
    return {(WORKBENCH / path).as_posix() for path in members}


def check_membership(manifest, expected, problems):
    record = json.loads(manifest.read_text(encoding="utf-8"))
    counts = Counter(entry["path"] for entry in record["specifications"])
    compare("Lock membership", expected, set(counts), problems)
    for path, count in counts.items():
        if count > 1:
            problems.append(f"Lock membership: duplicate {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--list-files", action="store_true", help="print repository-relative paths")
    mode.add_argument("--lock", type=Path, help="check membership in a specific lock file")
    args = parser.parse_args()
    bench = REPO / WORKBENCH
    problems = []
    try:
        members = golden_set(bench, problems)
        if not args.list_files:
            check_membership(args.lock or bench / "spec-lock.json", members, problems)
    except (OSError, ValueError, TypeError, KeyError) as error:
        problems.append(str(error))
    for problem in problems:
        print(f"problem: {problem}", file=sys.stderr)
    if problems:
        return 1
    if args.list_files:
        print("\n".join(sorted(members)))
    else:
        print(f"Golden set: 118 stories, 84 gallery records, 2035 gallery cases, "
              f"33 supplemental cases and {len(members)} lock paths.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
