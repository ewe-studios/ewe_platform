"""Check the Kit inventories for states, themes, source icons and Alert Dialog prompts.

Call validate with the workbench directory and a list for error messages.
The result maps each verified asset's absolute path to its allowed story folders.
The icon checksums match the files under crates/assets/assets/icons at Kit
revision 18cbaf6b64be0cc9d06115526bec6abb172bd21d.
"""

import csv
import hashlib
import re
from pathlib import Path


STATES = Path("design/explorer-review/reference/states")
ICONS = Path("design/kit-icons")
DIALOG_STORY = "76-alert-dialog"
DIALOGS = Path("stories") / DIALOG_STORY / "checks/04-acceptance/kit"
DIALOG_PROMPTS = {
    "Discard Draft": "default.png",
    "Delete File": "imperative.png",
    "Request Permission": "icon.png",
    "Delete Account": "destructive.png",
    "Continue without Title": "untitled.png",
    "Show Session Expiry": "expiry.png",
    "Install Update": "update.png",
    "Review Notice": "keyboard.png",
    "Open Confirmation": "confirm.png",
    "Close During Sync": "sync.png",
}
DIALOG_NAMES = {"gallery.png", *DIALOG_PROMPTS.values()}
THEMES = Path("stories/98-welcome/features/images")
THEME_NAMES = {"palette.jpg", "palette-dark.jpg", "theme-restored.jpg"}
THEME_STORIES = {"68-data-table", "98-welcome"}
INVENTORY = Path("checks/visual-reference/assets.tsv")
DIALOG_INVENTORY = INVENTORY.with_name("alert-dialog.tsv")
COLUMNS = ["path", "width", "height", "sha256", "stories"]
ICON_DOCUMENTS = {"LICENSE-APACHE", "LICENSE-LUCIDE", "README.md"}
ASSET_NAME = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*\.(?:jpg|png|svg)")
STORY_NAME = re.compile(r"[0-9]{2,3}-[a-z0-9]+(?:-[a-z0-9]+)*")
DIGEST = re.compile(r"[0-9a-f]{64}")
SIZE = re.compile(r"[1-9][0-9]{0,8}")


def capture_size(path):
    """Read the original size from a portable network graphics or JPEG file."""
    if path.suffix == ".jpg":
        return jpeg_size(path)
    with path.open("rb") as image:
        header = image.read(24)
    if len(header) != 24 or header[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR":
        raise ValueError("invalid PNG header")
    return int.from_bytes(header[16:20], "big"), int.from_bytes(header[20:24], "big")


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


def sha256(path):
    checksum = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(64 * 1024), b""):
            checksum.update(block)
    return checksum.hexdigest()


def has_symlink(root, relative):
    return any((root / part).is_symlink() for part in (relative, *relative.parents))


def read_inventory(root, errors, inventory=INVENTORY):
    path = root / inventory
    if has_symlink(root, inventory) or not path.is_file():
        errors.append(f"{inventory}: expected a regular inventory file without symbolic links")
        return {}
    records = {}
    names = set()
    try:
        with path.open(encoding="utf-8", newline="") as source:
            rows = csv.reader(source, delimiter="\t", quoting=csv.QUOTE_NONE)
            if next(rows, None) != COLUMNS:
                errors.append(f"{inventory}: expected columns {' '.join(COLUMNS)}")
                return {}
            for number, row in enumerate(rows, start=2):
                label = f"{inventory}:{number}"
                if len(row) != len(COLUMNS):
                    errors.append(f"{label}: expected five fields")
                    continue
                name, width, height, digest, stories = row
                relative = Path(name)
                state = relative.parent == STATES and relative.suffix in {".jpg", ".png"}
                theme = relative.parent == THEMES and relative.name in THEME_NAMES
                dialog = relative.parent == DIALOGS and relative.name in DIALOG_NAMES
                icon = relative.parent == ICONS and relative.suffix == ".svg"
                assigned = dialog if inventory == DIALOG_INVENTORY else (state or icon or theme)
                if name != relative.as_posix() or not ASSET_NAME.fullmatch(relative.name) or not assigned:
                    errors.append(f"{label}: invalid asset path {name!r}")
                    continue
                if relative in names:
                    errors.append(f"{label}: duplicate asset path {name}")
                    continue
                names.add(relative)
                if (state or theme or dialog) and SIZE.fullmatch(width) and SIZE.fullmatch(height):
                    dimensions = int(width), int(height)
                elif icon and not width and not height:
                    dimensions = None
                else:
                    errors.append(f"{label}: invalid dimensions for {name}")
                    continue
                folders = stories.split(",")
                if dialog and (folders != [DIALOG_STORY] or dimensions != (2000, 3500)):
                    errors.append(f"{label}: invalid Alert Dialog owner or size for {name}")
                    continue
                if (theme and set(folders) != THEME_STORIES) or len(folders) != len(set(folders)) or any(
                    not STORY_NAME.fullmatch(folder) or not (root / "stories" / folder).is_dir()
                    or has_symlink(root, Path("stories") / folder)
                    for folder in folders
                ):
                    errors.append(f"{label}: invalid story folders for {name}")
                    continue
                if not DIGEST.fullmatch(digest):
                    errors.append(f"{label}: invalid checksum for {name}")
                    continue
                records[relative] = dimensions, digest, set(folders)
    except (OSError, UnicodeError, csv.Error) as error:
        errors.append(f"{inventory}: {error}")
    return records


def validate(root, errors):
    """Append asset errors and return the approved story folders by verified path."""
    if root.is_symlink():
        errors.append(f"{root}: expected a workbench directory without symbolic links")
        return {}
    root = root.resolve()
    records = read_inventory(root, errors)
    records.update(read_inventory(root, errors, DIALOG_INVENTORY))
    result = {}
    groups = ((STATES, 41, set()), (ICONS, 87, ICON_DOCUMENTS), (THEMES, 3, set()),
              (DIALOGS, len(DIALOG_NAMES), {"README.md"}))
    for directory, count, documents in groups:
        expected = {path.name for path in records if path.parent == directory}
        if len(expected) != count:
            errors.append(f"{directory}: expected {count} inventory assets, found {len(expected)}")
        if has_symlink(root, directory) or not (root / directory).is_dir():
            errors.append(f"{directory}: expected an asset directory without symbolic links")
            continue
        try:
            entries = {entry.name: entry for entry in (root / directory).iterdir()}
        except OSError as error:
            errors.append(f"{directory}: {error}")
            continue
        for name in sorted(entries.keys() - expected - documents):
            errors.append(f"{directory / name}: unexpected asset directory entry")
        for name in sorted(documents & entries.keys()):
            if entries[name].is_symlink() or not entries[name].is_file():
                errors.append(f"{directory / name}: expected a regular file")
        for name in sorted(expected):
            relative = directory / name
            path = entries.get(name)
            if path is None:
                errors.append(f"{relative}: missing asset")
                continue
            if path.is_symlink() or not path.is_file():
                errors.append(f"{relative}: expected a regular asset file")
                continue
            dimensions, digest, stories = records[relative]
            asset_errors = len(errors)
            try:
                if dimensions is not None and capture_size(path) != dimensions:
                    errors.append(f"{relative}: incorrect dimensions, expected {dimensions}")
                if sha256(path) != digest:
                    errors.append(f"{relative}: checksum differs from the reviewed inventory")
                if len(errors) == asset_errors:
                    result[path.resolve()] = stories
            except (OSError, ValueError) as error:
                errors.append(f"{relative}: {error}")
    return result
