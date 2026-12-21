"""Compile the gallery examples. Check each scenario and its evidence links."""

from collections import Counter
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit

from gherkin.parser import Parser
from gherkin.pickles.compiler import Compiler

ROOT = Path(__file__).resolve().parents[2]


def check_steps(case):
    """Require one action between the setup and the visible outcome."""
    steps = case["steps"]
    types = [step["type"] for step in steps]
    errors = []
    if not re.fullmatch("C+AO+", "".join(kind[0] for kind in types)):
        errors.append("Use one action after setup and before observations.")
    for step in steps:
        if len(step["text"].split()) > 20:
            errors.append(f"Long step: {step['text']}")
        if "^" in step["text"]:
            errors.append("Separate the observations.")
    return errors


def check_example(name, story):
    folder = ROOT / "stories" / story / "checks/04-acceptance"
    path = ROOT / "stories" / story / "features/03-story.md"
    text = path.read_text(encoding="utf-8")
    blocks = re.findall(
        r"(?ms)^<!-- gallery-cases-start -->\s*^```gherkin\n(.*?)"
        r"^```\s*^<!-- gallery-cases-end -->$",
        text,
    )
    if len(blocks) != 1:
        return 0, ["Expected one marked Gherkin block in the gallery feature."]
    document = Parser().parse(blocks[0])
    document["uri"] = str(path)
    cases = Compiler().compile(document)
    errors = []
    if not cases or document["feature"]["name"] != f"{name} in the component gallery":
        errors.append("The page needs its own named examples.")
    for title, count in Counter(case["name"] for case in cases).items():
        if count > 1:
            errors.append(f"Repeated example: {title}")
    for case in cases:
        for problem in check_steps(case):
            errors.append(f"{case['name']}: {problem}")
    guide = (folder / "check.md").read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]+)\)", guide)
    if "../../features/03-story.md#scenarios" not in links:
        errors.append("Link the scenario file from the check.")
    for link in links:
        url = urlsplit(link)
        if not url.scheme and not (folder / unquote(url.path)).exists():
            errors.append(f"Broken link: {link}")
    return len(cases), errors


def main():
    records = (ROOT / "source-map.md").read_text(encoding="utf-8")
    pages = re.findall(r"^\| Gallery \| `([^`]+)` \| .*?stories/([^/]+)/", records, re.M)
    if len(pages) != 84 or any(len(set(column)) != 84 for column in zip(*pages)):
        raise SystemExit("Expected 84 distinct pages and story folders.")
    total = 0
    problems = []
    for name, story in pages:
        count, errors = check_example(name, story)
        total += count
        problems.extend(f"{story}: {error}" for error in errors)
    print(f"Pages: {len(pages)}. Scenarios: {total}. Problems: {len(problems)}.")
    for problem in problems:
        print(problem)
    return int(bool(problems))


if __name__ == "__main__":
    raise SystemExit(main())
