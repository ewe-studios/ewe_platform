#!/usr/bin/env python3
"""Check the Kit files listed in each component story."""

from __future__ import annotations

import argparse
from collections import Counter
import csv
from io import StringIO
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit
from unittest.mock import patch

import assets
from assets import has_symlink, jpeg_size, sha256, validate

ROOT = Path(__file__).resolve().parents[2]
DESIGN = ROOT / "design/explorer-review"
REFERENCE = DESIGN / "reference"
CHECK = Path("checks/02-visual-reference")
CAPTURE = re.compile(r"reference/(light|dark)/(\d{2})-[a-z0-9-]+\.jpg")
STATE_PREFIX = "reference/states/"
CONTINUATION = re.compile(r"-(?:page\d+|open)$")
GALLERY = re.compile(r"^\| Gallery \| \x60(\w+)\x60 \| \[[^\]]+\]\(stories/([\w-]+)/STORY\.md\) \|", re.M)
LINK = re.compile(r"(!?)\[[^\]\n]*\]\(\s*(<[^>]+>|[^\s)]+)")
IMAGE_WRAPPER = re.compile(r"\[!\[[^\]\n]*\]\([^)]*\)\]\(\s*(<[^>]+>|[^\s)]+)")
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


def image_target(document, link, embedded=False):
    try:
        destination = urlsplit(link.strip("<>"))
    except ValueError:
        return None
    path = Path(unquote(destination.path))
    if not embedded and path.suffix.lower() not in IMAGE_TYPES:
        return False
    if destination.scheme or destination.netloc or path.is_absolute():
        return None
    target = document.parent / path
    if has_symlink(ROOT, target.relative_to(ROOT)):
        return None
    return target.resolve()


def image_links(document, content=None):
    if content is None:
        content = read(document)
    links = [(link, bool(mark)) for mark, link in LINK.findall(content)]
    links.extend((link, False) for link in IMAGE_WRAPPER.findall(content))
    links.extend((link, True) for link in HTML_IMAGE.findall(content))
    links.extend((link, False) for link in LINK_DEFINITION.findall(content))
    for link, embedded in links:
        target = image_target(document, link, embedded)
        if target is not False:
            yield link, target


def inventory():
    with (DESIGN / "images.tsv").open(encoding="utf-8", newline="") as handle:
        rows = [row for row in csv.DictReader(handle, delimiter="\t")
                if row["path"].startswith("reference/")
                and not row["path"].startswith(STATE_PREFIX)]
    return {row["path"]: row["sha256"] for row in rows}, len(rows)


def catalog(errors):
    captures, indexed_count = inventory()
    disk_paths = {path.relative_to(DESIGN).as_posix() for path in REFERENCE.rglob("*") if path.is_file()
                  and not path.relative_to(DESIGN).as_posix().startswith(STATE_PREFIX)}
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


def visual_problems(document, feature, scenarios, content, images, secondary=frozenset()):
    """Compare the component record with its own assigned captures."""
    problems = []
    if not VISUAL_LINK.search(feature):
        problems.append("Link visuals.md directly from the gallery feature.")
    links = list(image_links(document, content))
    targets = {target for _, target in links}
    for path in sorted(images.keys() - targets):
        problems.append(f"Missing visual reference {path.parent.name}/{path.name}.")
    for link, target in links:
        if target not in images and target not in secondary:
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


def verify_visuals(story, feature, scenarios, expected, secondary, errors):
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
    for problem in visual_problems(document, feature, scenarios, read(document), images, secondary):
        errors.append(f"{story.name}: {problem}")


DETAIL_IMAGES = {
    "02-button": ("Kit icon-only commands below the selection group", "light/10-button-page2.jpg"),
    "52-accordion": ("Default and Custom style in Kit", "light/02-accordion.jpg"),
    "53-breadcrumb": ("Default and Interactive in Kit", "light/08-breadcrumb.jpg"),
    "103-icon": ("Six Kit Icon sections", "light/34-icon.jpg"),
}
DETAIL_EMBED = re.compile(r"^!\[([^\]\n]+)\]\(([^)\n]+)\)$", re.M)


def count_detail_images(document, content):
    expected = DETAIL_IMAGES.get(document.parents[1].name)
    if expected is None:
        return 0
    alt_text, file = expected
    return sum(
        1 for alt, link in DETAIL_EMBED.findall(content)
        if alt == alt_text and image_target(document, link, True) == REFERENCE / file
    )


def desktop_evidence(story, document, target):
    """Only a gallery comparison or desktop report can cite its own local capture."""
    folder = story / "checks/04-acceptance/desktop"
    if document != story / "features/03-story.md" and folder not in document.parents:
        return False
    if target is None or folder not in target.parents or target.suffix not in {".png", ".jpg"}:
        return False
    try:
        return target.is_file() and min(assets.capture_size(target)) > 0
    except (OSError, ValueError):
        return False


def verify_dialog_comparisons(document, content, errors):
    """Match each Kit prompt and its desktop result to the trigger above them."""
    pairs = re.findall(
        r"^### ([^\n]+)\n\n!\[\1 in Kit\]\(([^)]+)\)\n\n!\[Foundation on macOS\]\(([^)]+)\)$",
        content, re.M,
    )
    if Counter(title for title, _, _ in pairs) != Counter(assets.DIALOG_PROMPTS.keys()):
        errors.append("Alert Dialog needs one comparison for each Kit trigger.")
    for title, reference, evidence in pairs:
        expected = assets.DIALOG_PROMPTS.get(title)
        if not expected or image_target(document, reference, True) != ROOT / assets.DIALOGS / expected:
            errors.append(f"{title}: incorrect Kit prompt.")
        if not desktop_evidence(document.parents[1], document, image_target(document, evidence, True)):
            errors.append(f"{title}: missing desktop observation.")


def verify_gallery_feature(story, expected, secondary, errors):
    """Match each section image to its heading, theme and full-size link."""
    document = story / "features/03-story.md"
    if not document.is_file():
        errors.append(f"{story.name}: missing gallery feature.")
        return
    content = read(document)
    scenario_blocks = re.findall(
        r"^<!-- gallery-cases-start -->\n\n?```gherkin\n(.*?)^```\n\n?<!-- gallery-cases-end -->$",
        content,
        re.MULTILINE | re.DOTALL,
    )
    if len(scenario_blocks) != 1:
        errors.append(f"{story.name}: expected one marked gallery scenario block.")
    else:
        verify_visuals(story, content, scenario_blocks[0], expected, secondary, errors)
    if story.name == assets.DIALOG_STORY:
        verify_dialog_comparisons(document, content, errors)
    sections = re.findall(r"^## Kit sections and images[ \t]*$(.*?)(?=^## |\Z)", content, re.M | re.S)
    for section in sections:
        for link, target in image_links(document, section):
            if desktop_evidence(story, document, target):
                errors.append(f"{story.name}: desktop evidence in Kit section: {link}.")
    secondary_embeds = sum(
        1 for mark, link in LINK.findall(content)
        if mark and ((target := image_target(document, link, True)) in secondary
                     or desktop_evidence(story, document, target))
    )
    details = count_detail_images(document, content)
    required_details = int(story.name in DETAIL_IMAGES)
    if details != required_details:
        errors.append(f"{story.name}: expected {required_details} assigned detail image, found {details}.")
    images = re.findall(
        r"^### ((Light|Dark) · [^\n]+)\n\n\[!\[\1\]\(([^)]+)\)\]\(\3\)$",
        content,
        re.MULTILINE,
    )
    found = Counter()
    for _, appearance, path in images:
        target = image_target(document, path, True)
        if target is None:
            errors.append(f"{story.name}: invalid section image link {path}.")
            continue
        if target in secondary:
            continue
        if target.parent != REFERENCE / appearance.lower():
            errors.append(f"{story.name}: wrong appearance for {path}.")
        found[target] += 1
    wanted = Counter(DESIGN / path for path in expected)
    if content.count("![") != sum(found.values()) + secondary_embeds + required_details:
        errors.append(f"{story.name}: unexpected or malformed gallery image.")
    if found != wanted:
        missing = sorted(path.name for path in wanted - found)
        extra = sorted(path.name for path in found - wanted)
        errors.append(f"{story.name}: check section images. Missing {missing}. Extra {extra}.")


def secondary_problems(story, documents, known_images, secondary):
    problems = []
    linked = set()
    for document, content in documents:
        for link, target in image_links(document, content):
            if target in secondary:
                linked.add(target)
            elif target not in known_images and not desktop_evidence(story, document, target):
                problems.append(f"{document.relative_to(ROOT)}: unassigned Kit image: {link}.")
    for path in sorted(secondary - linked):
        problems.append(f"{story.name}: missing link to {path.relative_to(ROOT)}.")
    return problems


PREVIEW_BLOCK = re.compile(
    r"^<!-- story-kit-preview-start -->\n(.*?)^<!-- story-kit-preview-end -->$",
    re.MULTILINE | re.DOTALL,
)
PREVIEW_IMAGE = re.compile(r"^\[!\[([^\]\n]+)\]\(([^)]+)\)\]\(\2\)$", re.MULTILINE)


def preview_problems(document, content, expected, coverage):
    """Check that a story or component preview uses its assigned inventory."""
    blocks = PREVIEW_BLOCK.findall(content)
    if len(blocks) != 1:
        return ["Expected one marked Kit preview."]
    preview = blocks[0]
    images = PREVIEW_IMAGE.findall(preview)
    if coverage == "unavailable":
        if "![" in preview or "no Kit capture" not in preview or "#reference-images)" not in preview:
            return ["Describe the missing capture and link the source."]
        return []
    if len(images) != 1 or preview.count("![") != 1:
        return ["Use one named preview that opens its original image."]
    if image_target(document, images[0][1], True) not in expected:
        return ["Preview image is outside the assigned inventory."]
    if document.name == "01-base.md":
        if "context only" not in preview:
            return ["Label the base preview as context only."]
    else:
        anchor = ("kit-reference-for-this-shared-example" if coverage == "shared"
                  else "kit-sections-and-images")
        gallery = "features/03-story.md" if document.name == "STORY.md" else "03-story.md"
        if f"]({gallery}#{anchor})" not in preview:
            return ["Link the assigned gallery image section from the preview."]
        if coverage == "shared" and "shared Kit page" not in preview:
            return ["Identify the shared Kit page in the preview caption."]
    return []


def verify_story(story, captures, dedicated, secondary, errors):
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
        verify_gallery_feature(story, expected, secondary, errors)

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
            elif checksum != captures[path] or sha256(file) != checksum:
                errors.append(f"{name}: capture checksum differs: {path}.")
    if listed != expected:
        errors.append(f"{name}: missing captures: {', '.join(sorted(expected - listed)) or 'none'}.")
        errors.append(f"{name}: unexpected captures: {', '.join(sorted(listed - expected)) or 'none'}.")

    known_images = {DESIGN / path for path in captures}
    expected_images = {DESIGN / path for path in expected}
    previews = ("STORY.md", "features/01-base.md", "features/02-styled-component.md")
    for path in previews:
        document = story / path
        for problem in preview_problems(document, read(document), expected_images, coverage):
            errors.append(f"{name}/{path}: {problem}")
    review_images = [target for _, target in image_links(review, review_text)
                     if target not in secondary]
    if Counter(review_images) != Counter(expected_images):
        errors.append(f"{name}: check.md must link each expected image once.")
    documents = ((path, read(path)) for path in sorted(story.rglob("*.md")))
    errors.extend(secondary_problems(story, documents, known_images, secondary))
    return coverage, len(listed)


def evidence_self_test():
    """Keep product evidence separate from the Kit inputs."""
    story = ROOT / "stories/76-alert-dialog"
    gallery = story / "features/03-story.md"
    accept = story / "checks/04-acceptance"
    native = accept / "desktop/draft-confirm.png"
    prompt = accept / "kit/default.png"
    link = "../checks/04-acceptance/desktop/draft-confirm.png"
    embed = f"![Desktop]({link})"
    assert not secondary_problems(story, [(gallery, embed)], set(), set())
    assert not secondary_problems(story, [(accept / "desktop/results.md", "[Open](draft-confirm.png)")], set(), set())
    for bad in ("https://example.org/draft-confirm.png", str(native), link.replace("draft", "missing"),
                "../checks/04-acceptance/kit/unknown.png"):
        assert secondary_problems(story, [(gallery, f"![Desktop]({bad})")], set(), set())
    other = ROOT / "stories/75-alert"
    foreign = link.replace("../checks", "../../76-alert-dialog/checks")
    assert secondary_problems(other, [(other / "features/03-story.md", f"![Copy]({foreign})")], set(), set())
    assert secondary_problems(story, [(accept / "visuals.md", "![Copy](desktop/draft-confirm.png)")], set(), set())
    assert secondary_problems(story, [(gallery, embed)], set(), {prompt})
    with patch.object(Path, "is_symlink", lambda path: path.name == "desktop"):
        assert secondary_problems(story, [(gallery, embed)], set(), set())
    with patch("assets.capture_size", side_effect=ValueError("damaged")):
        assert secondary_problems(story, [(gallery, embed)], set(), set())
    errors = []
    owners = validate(ROOT, errors)
    assert not errors and owners[prompt] == {story.name}
    assert len(assets.read_inventory(ROOT, errors)) == 131
    assert len(assets.read_inventory(ROOT, errors, assets.DIALOG_INVENTORY)) == 11
    rows = read(ROOT / assets.DIALOG_INVENTORY)
    for invalid in (rows.replace("2000", "0"), rows.replace("\t76-alert-dialog", "\t75-alert")):
        problems = []
        with patch.object(Path, "open", return_value=StringIO(invalid)):
            assert not assets.read_inventory(ROOT, problems, assets.DIALOG_INVENTORY)
        assert problems
    secondary = {path for path, names in owners.items() if story.name in names}
    expected = catalog(errors)[1][story.name]
    content = read(gallery)
    original = "../../../design/explorer-review/" + next(iter(expected))
    assert original in content

    def gallery_errors(text):
        problems = []
        with patch(__name__ + ".read", lambda doc: text if doc == gallery else doc.read_text(encoding="utf-8")):
            verify_gallery_feature(story, expected, secondary, problems)
        return problems

    assert not gallery_errors(content)
    assert gallery_errors(content.replace("kit/default.png", "desktop/draft-confirm.png"))
    assert gallery_errors(content.replace("kit/default.png", "kit/imperative.png"))
    assert gallery_errors(content.replace("desktop/draft-confirm.png", "kit/default.png"))
    assert gallery_errors(content.replace(original, link))
    assert gallery_errors(content.replace(original, "../checks/04-acceptance/kit/default.png"))
    assert gallery_errors(content.replace("## Kit sections and images", "## Kit sections and images\n" + embed))
    with patch("assets.sha256", lambda path: "0" * 64 if path == prompt else sha256(path)):
        assert prompt not in validate(ROOT, errors)
        assert any("kit/default.png: checksum" in error for error in errors)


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
    story = document.parents[2]
    state = REFERENCE / "states/example.png"
    state_link = f"![State]({base}/states/example.png)"
    icon = ROOT / "design/kit-icons/example.svg"
    icon_link = "[Icon](../../../../design/kit-icons/example.svg)"
    check("state assigned to another story", "Unassigned visual reference", body=record + state_link)
    assert not visual_problems(document, feature, scenarios, record + state_link, images, {state})

    assigned = {state, icon}
    assert not secondary_problems(story, [(document, state_link + icon_link)], images, assigned)
    assert secondary_problems(story, [(document, state_link)], images, assigned) == [
        f"{story.name}: missing link to design/kit-icons/example.svg."
    ]
    assert len(secondary_problems(story, [(document, state_link)], images, set())) == 1
    assert len(secondary_problems(
        story, [(document, "![State](https://example.org/download)")], images, set()
    )) == 1
    assert len(secondary_problems(
        story, [(document, f"[{state_link}](https://example.org/copy.png)" + icon_link)], images, assigned
    )) == 1
    with patch.object(Path, "is_symlink", lambda path: path.name == state.name):
        assert secondary_problems(story, [(document, state_link)], images, {state}) == [
            f"{document.relative_to(ROOT)}: unassigned Kit image: {base}/states/example.png.",
            f"{story.name}: missing link to design/explorer-review/reference/states/example.png.",
        ]
    gallery = story / "features/03-story.md"
    detail = "![Default and Interactive in Kit](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)"
    assert count_detail_images(gallery, detail) == 1
    assert count_detail_images(gallery, detail + "\n" + detail) == 2
    assert not count_detail_images(gallery, detail.replace("08-breadcrumb", "02-accordion"))
    assert not count_detail_images(gallery, detail.replace("Interactive", "Interactivity"))
    assert not count_detail_images(ROOT / "stories/52-accordion/features/03-story.md", detail)
    preview_document = story / "STORY.md"
    preview_path = "../../design/explorer-review/reference/light/08-breadcrumb.jpg"
    marked_preview = (
        "<!-- story-kit-preview-start -->\n"
        f"[![Default and Interactive]({preview_path})]({preview_path})\n"
        "[Gallery](features/03-story.md#kit-sections-and-images)\n"
        "<!-- story-kit-preview-end -->"
    )
    assert not preview_problems(preview_document, marked_preview, images, "dedicated")
    assert preview_problems(preview_document, "", images, "dedicated")
    wrong_image = marked_preview.replace("08-breadcrumb.jpg", "02-accordion.jpg")
    assert preview_problems(preview_document, wrong_image, images, "dedicated")
    shared = marked_preview.replace(
        "[Gallery](features/03-story.md#kit-sections-and-images)",
        "[shared Kit page](features/03-story.md#kit-reference-for-this-shared-example)",
    )
    assert not preview_problems(preview_document, shared, images, "shared")
    assert preview_problems(preview_document, shared.replace("shared Kit page", "page"), images, "shared")
    absent = (
        "<!-- story-kit-preview-start -->\n"
        "The inventory has no Kit capture. See the [source](research/01-source.md#reference-images).\n"
        "<!-- story-kit-preview-end -->"
    )
    assert not preview_problems(preview_document, absent, set(), "unavailable")
    assert preview_problems(preview_document, absent.replace("#reference-images", ""), set(), "unavailable")
    assert preview_problems(preview_document, marked_preview, set(), "unavailable")
    evidence_self_test()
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
    assignments = validate(ROOT, errors)
    counts = Counter()
    dedicated_captures = 0
    for story in stories:
        secondary = {path for path, owners in assignments.items() if story.name in owners}
        coverage, capture_count = verify_story(story, captures, dedicated, secondary, errors)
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
