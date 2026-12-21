"""Measure the painted ring in a 1141 by 1399 light capture."""

import math
import subprocess
import sys


def measure(path):
    dimensions = subprocess.check_output(["magick", "identify", "-format", "%w %h", path])
    if dimensions != b"1141 1399":
        raise SystemExit(f"Expected 1141 by 1399 pixels, got {dimensions!r}")
    pixels = subprocess.check_output([
        "magick", path, "-crop", "16x16+626+389", "-depth", "8", "gray:-"
    ])
    if len(pixels) != 256:
        raise SystemExit("Expected one 16 by 16 ring")

    # Sample the middle of each 18 degree sector, clockwise from the top.
    for sector in range(20):
        angle = math.radians(9 + 18 * sector)
        x = math.floor(8 + 6.8 * math.sin(angle))
        y = math.floor(8 - 6.8 * math.cos(angle))
        shade = pixels[16 * y + x]
        low, high = (0, 120) if sector < 9 else (150, 230)
        if not low <= shade <= high:
            raise SystemExit(
                f"Sector {sector + 1} at ({626+x}, {389+y}) has gray {shade}, "
                f"expected {low} through {high}"
            )
    if pixels[8 * 16 + 8] < 235:
        raise SystemExit("Expected a hollow center")
    print("Nine dark sectors, eleven pale sectors and a hollow center")


if __name__ == "__main__":
    measure(sys.argv[1])
