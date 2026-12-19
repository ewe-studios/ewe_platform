"""Compile all Gherkin in the component feature documents."""

from collections import Counter
from pathlib import Path
import re

from gherkin.errors import CompositeParserException
from gherkin.parser import Parser
from gherkin.pickles.compiler import Compiler

ROOT = Path(__file__).resolve().parents[2]
FEATURES = ("01-base.md", "02-styled-component.md", "03-story.md")
EXPECTED_CASES = {"gallery": 2035, "supplemental": 33, "additional": 1027}
DOCUMENT_ITEMS = re.compile(
    r"^(?:(?P<heading>#{1,6}[ \t]+[^\n]+)|"
    r"<!-- (?P<kind>gallery|supplemental)-cases-(?P<edge>start|end) -->|"
    r"```(?P<info>[^\n]*)\n(?P<fence>.*?)^```[ \t]*$)",
    re.MULTILINE | re.DOTALL,
)


def check_document(path, counts, problems):
    """Compile each fence with its own fixture and check its section."""
    body = path.read_text(encoding="utf-8")
    title = re.search(r"^# +(.+)$", body, re.MULTILINE)
    if not title:
        problems.append(f"{path}: missing document title")
        return

    section = ""
    kind = "additional"
    fences = 0
    for item in DOCUMENT_ITEMS.finditer(body):
        heading = item["heading"]
        if heading and heading.startswith("## "):
            section = heading[3:].strip()
        if item["edge"] == "start":
            kind = item["kind"]
        elif item["edge"] == "end":
            kind = "additional"
        if (item["info"] or "").strip().lower() != "gherkin":
            continue

        fences += 1
        line = body.count("\n", 0, item.start()) + 1
        location = f"{path}:{line}"
        if section != "Scenarios":
            problems.append(f"{location}: put the Gherkin fence under Scenarios")

        source = item["fence"]
        if re.match(r"\s*Rule:", source):
            source = f"Feature: {title[1]}\n{source}"
        try:
            document = Parser().parse(source)
            document["uri"] = location
            cases = Compiler().compile(document)
        except CompositeParserException as error:
            problems.append(f"{location}: {error}")
            continue
        if not cases:
            problems.append(f"{location}: Gherkin fence has no compiled cases")
        counts[kind] += len(cases)

    if not fences:
        problems.append(f"{path}: expected a Gherkin fence")
    counts["fences"] += fences


def main():
    counts = Counter()
    problems = []
    for number in range(2, 120):
        stories = sorted((ROOT / "stories").glob(f"{number:02d}-*"))
        if len(stories) != 1:
            problems.append(f"Story {number}: expected one story directory")
            continue
        for name in FEATURES:
            path = stories[0] / "features" / name
            if not path.is_file():
                problems.append(f"{path}: missing feature")
                continue
            check_document(path, counts, problems)
            counts["features"] += 1

    for kind, expected in EXPECTED_CASES.items():
        if counts[kind] != expected:
            problems.append(f"Expected {expected} {kind} cases. Found {counts[kind]}.")
    for problem in problems:
        print(problem)
    summary = ", ".join(f"{counts[kind]} {kind}" for kind in EXPECTED_CASES)
    print(f"Features: {counts['features']}. Fences: {counts['fences']}. "
          f"Cases: {sum(counts[kind] for kind in EXPECTED_CASES)} ({summary}). Problems: {len(problems)}.")
    return bool(problems)


if __name__ == "__main__":
    raise SystemExit(main())
