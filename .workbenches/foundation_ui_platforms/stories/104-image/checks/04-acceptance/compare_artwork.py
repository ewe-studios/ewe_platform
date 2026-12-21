"""Compare painted Image symbols with the light Kit capture at native size."""

import argparse
from pathlib import Path
import subprocess


REFERENCE = Path(__file__).resolve().parents[4] / "design/explorer-review/reference/light/35-image.jpg"
REGIONS = {
    "Python white symbol": (652, 289, 690, 327, "white"),
    "Rust white gear and R": (709, 289, 748, 329, "white"),
    "blue square": (628, 265, 709, 352, "blue"),
    "gold circle": (703, 265, 772, 352, "gold"),
    "dimension line": (760, 305, 769, 350, "dark"),
}


def pixels(path):
    """Read only the artwork rectangle from the full window."""
    size = subprocess.check_output(["magick", "identify", "-format", "%wx%h", str(path)])
    if size != b"1141x1399":
        raise ValueError(f"{path} needs 1141 by 1399 pixels, got {size!r}")
    data = subprocess.check_output([
        "magick", str(path), "-crop", "160x100+618+260", "+repage",
        "-depth", "8", "rgb:-",
    ])
    if len(data) != 160 * 100 * 3:
        raise ValueError(f"Unexpected image data from {path}")
    return data


def mask(data, region):
    left, top, right, bottom, color = region
    points = set()
    for y in range(top, bottom):
        for x in range(left, right):
            index = 3 * (160 * (y - 260) + x - 618)
            red, green, blue = data[index:index + 3]
            matches = {
                "white": min(red, green, blue) > 235,
                "blue": blue - red > 70 and blue > green,
                "gold": red - blue > 70 and green - blue > 70,
                "dark": max(red, green, blue) < 150,
            }
            if matches[color]:
                points.add((x, y))
    return points


def differences(reference, actual):
    for name, region in REGIONS.items():
        expected = mask(reference, region)
        observed = mask(actual, region)
        if not expected:
            raise ValueError(f"Missing reference pixels for {name}")
        overlap = len(expected & observed) / len(expected | observed)
        if overlap < 0.75:
            yield f"{name} has {overlap:.1%} pixel overlap"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("local", type=Path)
    parser.add_argument("server", type=Path)
    args = parser.parse_args()
    if args.local.samefile(args.server):
        parser.error("Supply separate Local and signed Server captures")
    reference = pixels(REFERENCE)
    failures = []
    for mode, path in vars(args).items():
        failures.extend(f"{mode} {error}" for error in differences(reference, pixels(path)))
    if failures:
        raise SystemExit("\n".join(failures))
    print("Both captures match all five artwork regions. Check the fine guides manually.")


if __name__ == "__main__":
    main()
