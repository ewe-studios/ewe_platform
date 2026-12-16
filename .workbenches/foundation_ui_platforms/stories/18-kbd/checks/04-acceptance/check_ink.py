"""Compare the painted Mac hints with the light Kit capture at its native size."""

import argparse
from itertools import groupby
from pathlib import Path
import subprocess
import sys

REFERENCE = Path(__file__).resolve().parents[4] / "design/explorer-review/reference/light/38-kbd.jpg"
WIDTH, HEIGHT = 1141, 1399
# Each row gives the top, height, and the left and width of each hint.
ROWS = (
    (220, 16, (("⇧⌘P", 564, 39), ("⌃⌘T", 611, 38), ("⌘-", 657, 25),
               ("⌘+", 690, 27), ("⎋", 725, 20), ("⌫", 753, 21),
               ("/", 782, 20), ("⏎", 810, 21))),
    (369, 18, (("⇧⌘P", 638, 41), ("⌃⌘T", 687, 40), ("⏎", 735, 23))),
    (521, 16, (("Esc", 602, 29), ("⌘1–9", 639, 40), ("↑↓", 687, 27))),
    (520, 18, (("Enter / Tab", 722, 71),)),
)


def read_pixels(path):
    """Read grayscale pixels without resizing the window."""
    size = subprocess.check_output(["magick", "identify", "-format", "%wx%h", path])
    if size != f"{WIDTH}x{HEIGHT}".encode():
        raise ValueError(f"{path}: expected {WIDTH}x{HEIGHT}, got {size!r}")
    return subprocess.check_output(["magick", path, "-depth", "8", "gray:-"])


def ink(image, left, top, width, height):
    return {(x, y) for y in range(top, top + height) for x in range(left, left + width)
            if image[y * WIDTH + x] < 200}


def compare(reference, capture):
    """Check each separate span of ink, including the sign after each Command symbol."""
    for top, height, hints in ROWS:
        for label, left, width in hints:
            expected = ink(reference, left, top, width, height)
            actual = ink(capture, left, top, width, height)
            context = f"{label} at ({left}, {top})"
            if any(x in (left, left + width - 1) or y in (top, top + height - 1)
                   for x, y in actual):
                yield f"{context}: ink touches the key boundary"
            columns = sorted({x for x, _ in expected})
            for _, group in groupby(enumerate(columns), lambda item: item[1] - item[0]):
                span = {x for _, x in group}
                marks = {(x, y) for x, y in expected if x in span}
                if len(marks & actual) < 0.85 * len(marks):
                    yield f"{context}: missing or shifted strokes in columns {min(span)}–{max(span)}"
            if len(actual - expected) > 0.15 * len(expected):
                yield f"{context}: extra ink"
            if label == "⌘-" and not all((x, 229) in actual for x in range(673, 677)):
                yield f"{context}: incomplete minus"
            if label == "⌘+":
                if not all((x, 229) in actual for x in range(706, 712)):
                    yield f"{context}: incomplete horizontal stroke"
                if not all((708, y) in actual or (709, y) in actual for y in range(226, 232)):
                    yield f"{context}: incomplete vertical stroke"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    errors = list(compare(read_pixels(REFERENCE), read_pixels(args.capture.resolve())))
    for error in errors:
        print(error, file=sys.stderr)
    print(f"Checked 15 hints. Problems: {len(errors)}")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
