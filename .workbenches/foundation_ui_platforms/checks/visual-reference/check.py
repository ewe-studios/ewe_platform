#!/usr/bin/env python3
"""Check the Kit files listed in each component story."""

from __future__ import annotations

import argparse
from collections import Counter
import csv
import hashlib
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[2]
DESIGN = ROOT / "design/explorer-review"
REFERENCE = DESIGN / "reference"
CHECK = Path("checks/02-visual-reference")
CAPTURE = re.compile(r"reference/(light|dark)/(\d{2})-[a-z0-9-]+\.jpg")
CONTINUATION = re.compile(r"-(?:page\d+|open)$")
GALLERY = re.compile(r"^\| Gallery \| \x60(\w+)\x60 \| \[[^\]]+\]\(stories/([\w-]+)/STORY\.md\) \|", re.M)
LINK = re.compile(r"!?\[[^\]\n]*\]\(\s*(<[^>]+>|[^\s)]+)")
HTML_IMAGE = re.compile(r"""<img\b[^>]*?\bsrc\s*=\s*["']([^"']+)["']""", re.I)
LINK_DEFINITION = re.compile(r"^\s*\[[^\]\n]+\]:\s*(<[^>]+>|[^\s]+)", re.M)
IMAGE_TYPES = {".avif", ".bmp", ".gif", ".jpeg", ".jpg", ".png", ".svg", ".webp"}


def read(path):
    return path.read_text(encoding="utf-8")


def normalized(value):
    return re.sub(r"[^a-z0-9]", "", value.lower())


def primary_name(path):
    stem = CONTINUATION.sub("", Path(path).stem)
    name = stem.split("-", 1)[1].removesuffix("-visual-only")
    return "welcome" if name == "introduction" else normalized(name)


def image_links(document, content=None):
    if content is None:
        content = read(document)
    links = LINK.findall(content) + HTML_IMAGE.findall(content) + LINK_DEFINITION.findall(content)
    for link in links:
        destination = urlsplit(link.strip("<>"))
        path = unquote(destination.path)
        if Path(path).suffix.lower() in IMAGE_TYPES:
            if destination.scheme or destination.netloc or Path(path).is_absolute():
                yield link, None
            else:
                yield link, (document.parent / path).resolve()


def inventory():
    with (DESIGN / "images.tsv").open(encoding="utf-8", newline="") as handle:
        rows = [row for row in csv.DictReader(handle, delimiter="\t")
                if row["path"].startswith("reference/")]
    return {row["path"]: row["sha256"] for row in rows}, len(rows)


def digest(path):
    checksum = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(65536), b""):
            checksum.update(block)
    return checksum.hexdigest()


def catalog(errors):
    captures, indexed_count = inventory()
    disk_paths = {path.relative_to(DESIGN).as_posix() for path in REFERENCE.rglob("*") if path.is_file()}
    if indexed_count != 138 or len(captures) != 138 or captures.keys() != disk_paths:
        errors.append("Expected the same 138 distinct Kit captures on disk and in images.tsv.")
        errors.append(f"Missing from disk: {', '.join(sorted(captures.keys() - disk_paths))}")
        errors.append(f"Missing from images.tsv: {', '.join(sorted(disk_paths - captures.keys()))}")

    registrations = GALLERY.findall(read(ROOT / "source-map.md"))
    panels = {normalized(name): story for name, story in registrations}
    if len(registrations) != 84 or len(panels) != 84 or len(set(panels.values())) != 84:
        errors.append("Expected 84 unique Kit gallery registrations and dedicated component stories.")
    dedicated = {story: set() for story in panels.values()}
    primary_panels = Counter()
    primary_stems = {Path(path).stem for path in captures if path.startswith("reference/light/")
                     and not CONTINUATION.search(Path(path).stem)}
    for path in captures:
        match = CAPTURE.fullmatch(path)
        if not match:
            errors.append(f"Invalid canonical capture path: {path}")
            continue
        stem = CONTINUATION.sub("", Path(path).stem)
        if stem not in primary_stems:
            errors.append(f"Capture has no matching primary light frame: {path}")
        panel = primary_name(path)
        if panel not in panels:
            errors.append(f"Capture has no dedicated gallery story: {path}")
            continue
        dedicated[panels[panel]].add(path)
        if match.group(1) == "light" and not CONTINUATION.search(Path(path).stem):
            primary_panels[panel] += 1
    if primary_panels != Counter(panels.keys()):
        errors.append("Expected one primary light capture for each registered Kit gallery panel.")
    return captures, dedicated


def research_captures(story, captures):
    source = story / "research/01-source.md"
    targets = {target for _, target in image_links(source)}
    return {name for name in captures if DESIGN / name in targets}


# Tree and Shell describe their examples in prose instead of heading tables.
PROSE_SECTIONS = {
    "70-tree": ("Select Item", "File tree"),
    "108-shell": ("Rust", "JavaScript", "Render frequency", "Native motion", "Where the boundary is"),
}
DIMENSIONS = re.compile(r"\b(\d+)\s*(?:×|by|[xX])\s*(\d+)\b")
VISUAL_LINK = re.compile(r"\]\(\.\./checks/04-acceptance/visuals\.md(?:#[^)]*)?\)")


def jpeg_size(path):
    """Read width and height from the JPEG frame before the scan data."""
    with path.open("rb") as source:
        if source.read(2) == b"\xff\xd8":
            while source.read(1) == b"\xff":
                marker = source.read(1)
                while marker == b"\xff":
                    marker = source.read(1)
                if marker in (b"", b"\xda", b"\xd9"):
                    break
                size = int.from_bytes(source.read(2), "big")
                if size < 2:
                    break
                if marker in (b"\xc0", b"\xc1", b"\xc2"):
                    header = source.read(5)
                    if len(header) == 5:
                        return int.from_bytes(header[3:], "big"), int.from_bytes(header[1:3], "big")
                    break
                source.seek(size - 2, 1)
    raise ValueError(f"No supported image header in {path.name}")


def headings(name, scenarios):
    sections = []
    inside = False
    for line in scenarios.splitlines():
        if not line.strip().startswith("|"):
            inside = False
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if cells == ["Heading", "Description"]:
            inside = True
        elif inside and not re.fullmatch(r"[-:]+", cells[0]):
            sections.append(cells[0])
    return sections or PROSE_SECTIONS.get(name, ())


# A coordinate, interval, length or coordinate pair supplies a measurement.
MEASURE = re.compile(
    r"\b[xy]\s*=?\s*\d|\d\s*[-–,]\s*\d|\d[ -]*(?:pixels?|px|rem)\b", re.I
)


def visible_text(content):
    """Ignore file names, section anchors and numbers in link destinations."""
    text = LINK_DEFINITION.sub("", content)
    text = re.sub(r"\]\([^)]*\)|\]\[[^\]]*\]", "]", text)
    return text


def visual_problems(document, feature, scenarios, content, images):
    """Compare the component record with its own assigned captures."""
    problems = []
    if not VISUAL_LINK.search(feature):
        problems.append("Link visuals.md directly from the gallery feature.")
    links = list(image_links(document, content))
    targets = {target for _, target in links}
    for path in sorted(images.keys() - targets):
        problems.append(f"Missing visual reference {path.parent.name}/{path.name}.")
    for link, target in links:
        if target not in images:
            problems.append(f"Unassigned visual reference {link}.")

    # The first size describes the original capture. Later sizes can describe controls.
    text = re.sub(r"(?<=\d),(?=\d{3}\b)", "", visible_text(content))
    title = normalized(text.partition("\n")[0])
    for panel in {primary_name(path) for path in images}:
        if not title.startswith(panel) and not (panel == "welcome" and title.startswith("introduction")):
            problems.append(f"Wrong visual record title for {panel}.")
    size = DIMENSIONS.search(text)
    if not size:
        problems.append("State the original capture dimensions.")
    else:
        declared = tuple(map(int, size.groups()))
        for path, actual in images.items():
            if declared != actual:
                problems.append(f"Capture size {declared} differs from {path.name} {actual}.")

    sections = headings(document.parents[2].name, scenarios)
    if not sections:
        problems.append("Missing gallery heading table.")
    if not MEASURE.search(DIMENSIONS.sub("", text)):
        problems.append("Missing numeric layout evidence beyond capture dimensions.")
    for section in sections:
        if section != "Page" and not re.search(r"(?<!\w)" + re.escape(section) + r"(?!\w)", text, re.I):
            problems.append(f"Missing gallery section: {section}.")
    return problems


def verify_visuals(story, feature, scenarios, expected, errors):
    document = story / "checks/04-acceptance/visuals.md"
    if not document.is_file():
        errors.append(f"{story.name}: missing visuals.md.")
        return
    images = {}
    for name in sorted(expected):
        path = DESIGN / name
        try:
            images[path] = jpeg_size(path)
        except (OSError, ValueError) as error:
            errors.append(f"{story.name}: {error}")
    for problem in visual_problems(document, feature, scenarios, read(document), images):
        errors.append(f"{story.name}: {problem}")


def verify_gallery_feature(story, expected, errors):
    """Match each section image to its heading, theme and full-size link."""
    document = story / "features/03-story.md"
    if not document.is_file():
        errors.append(f"{story.name}: missing gallery feature.")
        return
    content = read(document)
    scenarios = story / "checks/04-acceptance/gallery.feature"
    if not scenarios.is_file() or "](../checks/04-acceptance/gallery.feature)" not in content:
        errors.append(f"{story.name}: missing acceptance scenarios or feature link.")
    if scenarios.is_file():
        verify_visuals(story, content, read(scenarios), expected, errors)
    images = re.findall(
        r"^### ((Light|Dark) · [^\n]+)\n\n\[!\[\1\]\(([^)]+)\)\]\(\3\)$",
        content,
        re.MULTILINE,
    )
    found = Counter()
    for _, appearance, path in images:
        target = (document.parent / path).resolve()
        if target.parent != REFERENCE / appearance.lower():
            errors.append(f"{story.name}: wrong appearance for {path}.")
        found[target] += 1
    wanted = Counter(DESIGN / path for path in expected)
    if found != wanted or content.count("![") != len(images):
        missing = sorted(path.name for path in wanted - found)
        extra = sorted(path.name for path in found - wanted)
        errors.append(f"{story.name}: check section images. Missing {missing}. Extra {extra}.")


def verify_story(story, captures, dedicated, errors):
    name = story.name
    check = story / CHECK
    review = check / "check.md"
    manifest = check / "references.tsv"
    if not review.is_file() or not manifest.is_file():
        errors.append(f"{name}: missing check.md or references.tsv.")
        return "missing", 0
    research = research_captures(story, captures)
    expected = dedicated.get(name, research)
    coverage = "dedicated" if name in dedicated else "shared" if expected else "unavailable"
    if name in dedicated and research != expected:
        errors.append(f"{name}: research must link the complete dedicated capture set.")

    if name in dedicated:
        verify_gallery_feature(story, expected, errors)

    review_text = read(review)
    if f"**Capture coverage** {coverage}" not in review_text:
        errors.append(f"{name}: check.md must identify {coverage} capture coverage.")
    for link in ("../../features/02-styled-component.md", "../../features/03-story.md",
                 "../../research/01-source.md", "references.tsv"):
        if f"]({link})" not in review_text:
            errors.append(f"{name}: check.md must link {link}.")
    listed = set()
    with manifest.open(encoding="utf-8", newline="") as handle:
        records = csv.DictReader(handle, delimiter="\t")
        if records.fieldnames != ["path", "sha256"]:
            errors.append(f"{name}: use the path and sha256 columns in references.tsv.")
            return coverage, 0
        for record in records:
            path = record["path"]
            if None in record or path in listed:
                errors.append(f"{name}: invalid or duplicate manifest row {path!r}.")
            listed.add(path)
            if path not in captures:
                errors.append(f"{name}: capture is outside the Kit inventory: {path!r}.")
                continue
            file = DESIGN / path
            checksum = record["sha256"]
            if file.resolve() != file or not file.is_file():
                errors.append(f"{name}: capture is missing or uses a symbolic link: {path}.")
            elif checksum != captures[path] or digest(file) != checksum:
                errors.append(f"{name}: capture checksum differs: {path}.")
    if listed != expected:
        errors.append(f"{name}: missing captures: {', '.join(sorted(expected - listed)) or 'none'}.")
        errors.append(f"{name}: unexpected captures: {', '.join(sorted(listed - expected)) or 'none'}.")

    known_images = {DESIGN / path for path in captures}
    expected_images = {DESIGN / path for path in expected}
    review_images = [target for _, target in image_links(review)]
    if Counter(review_images) != Counter(expected_images):
        errors.append(f"{name}: check.md must link each expected image once.")
    for document in sorted(story.rglob("*.md")):
        for link, target in image_links(document):
            if target not in known_images:
                errors.append(f"{document.relative_to(ROOT)}: image outside canonical Kit captures: {link}.")
    return coverage, len(listed)


def self_test():
    """Change one input at a time without writing a story or an image."""
    document = ROOT / "stories/53-breadcrumb/checks/04-acceptance/visuals.md"
    feature = "[Visual checks](../checks/04-acceptance/visuals.md#default)"
    scenarios = "| Heading | Description |\n| Default | First path |\n| Interactive | Second path |"
    base = "../../../../design/explorer-review/reference"
    picture = f"[Kit]({base}/light/08-breadcrumb.jpg)"
    record = f"# Breadcrumb visual checks\n{picture}\n1,141 by 1,399 pixels.\nDefault and Interactive start at x 271."
    images = {REFERENCE / "light/08-breadcrumb.jpg": (1141, 1399)}

    def check(title, expected, *, link=feature, cases=scenarios, body=record, files=images):
        found = visual_problems(document, link, cases, body, files)
        if expected is None:
            correct = not found
        else:
            correct = bool(found) and all(problem.startswith(expected) for problem in found)
        if not correct:
            raise AssertionError(f"{title}: expected {expected!r}, found {found!r}")

    check("valid", None)
    check("reference link", None, body=record.replace(picture, "[Kit][view]") +
          f"\n[view]: {base}/light/08-breadcrumb.jpg")
    check("control dimensions", None, body=record + " A control measures 32 × 32 pixels.")
    check("wrong page", "Wrong visual record title", body=record.replace("Breadcrumb", "Avatar"))
    check("no feature link", "Link visuals.md", link="visuals.md")
    check("wrong feature link", "Link visuals.md", link=feature.replace("04-acceptance", "other"))
    check("missing capture", "Missing visual reference", body=record.replace(picture, ""))
    check("missing continuation", "Missing visual reference",
          files={**images, REFERENCE / "light/08-breadcrumb-page2.jpg": (1141, 1399)})
    check("wrong component", "Unassigned visual reference", body=record + f" [Other]({base}/light/06-avatar.jpg)")
    check("remote copy", "Unassigned visual reference", body=record + " [Copy](https://example.org/08-breadcrumb.jpg)")
    check("Explorer image", "Unassigned visual reference", body=record + ' <img src="explorer.png">')
    check("width", "Capture size", body=record.replace("1,141", "1,142"))
    check("height", "Capture size", body=record.replace("1,399", "1,398"))
    check("missing dimensions", "State the original", body=record.replace("1,141 by 1,399 pixels.", ""))
    check("only capture size", "Missing numeric", body=record.replace(" at x 271", ""))
    check("no headings", "Missing gallery heading", cases="")
    check("missing section", "Missing gallery section", body=record.replace("Interactive", "Interactivity"))
    check("section only in path", "Missing gallery section",
          body=record.replace("Interactive", "[Other](Interactive.md)"))
    print("Visual checks accept the controls and reject all altered records.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--story", metavar="FOLDER", help="check one numbered component story folder")
    parser.add_argument("--self-test", action="store_true", help="test controlled changes in memory")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return False
    errors = []
    captures, dedicated = catalog(errors)
    stories = sorted(path for path in (ROOT / "stories").iterdir()
                     if path.is_dir() and re.fullmatch(r"\d{2,3}-[\w-]+", path.name)
                     and 2 <= int(path.name.split("-", 1)[0]) <= 119)
    if len(stories) != 118:
        errors.append(f"Expected 118 component story directories. Found {len(stories)}.")
    if args.story:
        stories = [story for story in stories if story.name == args.story]
        if not stories:
            parser.error(f"unknown component story: {args.story}")
    counts = Counter()
    dedicated_captures = 0
    for story in stories:
        coverage, capture_count = verify_story(story, captures, dedicated, errors)
        counts[coverage] += 1
        if coverage == "dedicated":
            dedicated_captures += capture_count
    for error in errors:
        print(error)
    print(f"Stories: {len(stories)}. Dedicated: {counts['dedicated']}. "
          f"Shared: {counts['shared']}. Unavailable: {counts['unavailable']}. "
          f"Dedicated captures checked: {dedicated_captures}/{len(captures)}. Problems: {len(errors)}.")
    return bool(errors)


if __name__ == "__main__":
    raise SystemExit(main())
