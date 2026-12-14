#!/usr/bin/env python3
"""Write and validate native version 6 agent preset rows."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


ARCHES = ("x86_64", "aarch64")
DRIVERS = ("firecracker", "libkrun")
TAG_RE = re.compile(r"^agent_sandbox-v[0-9]+\.[0-9]+\.[0-9]+$")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def checked_artifact(directory: Path, name: str) -> dict[str, str]:
    path = directory / name
    if path.is_symlink() or not path.is_file() or path.stat().st_size == 0:
        raise ValueError(f"missing or invalid artifact: {name}")
    digest = sha256(path)
    sidecar = directory / f"{name}.sha256"
    if sidecar.is_symlink() or not sidecar.is_file():
        raise ValueError(f"missing checksum: {name}.sha256")
    expected = f"{digest}  {name}\n"
    if sidecar.read_text(encoding="ascii") != expected:
        raise ValueError(f"checksum differs: {name}")
    return {"location": name, "sha256": digest}


def read_base(root: Path) -> str:
    source = root / "backends/foundation_sandbox_release/src/preset.rs"
    match = re.search(r'^pub const AGENT_RPC_BASE: &str = "([^"]+)";', source.read_text(), re.M)
    if match is None:
        raise ValueError("cannot read the agent preset base from source")
    return match.group(1)


def create_rows(root: Path, release_tag: str, arch: str, dist: Path, output: Path) -> None:
    if not TAG_RE.fullmatch(release_tag):
        raise ValueError("invalid Sandbox release tag")
    if arch not in ARCHES:
        raise ValueError(f"unsupported architecture: {arch}")

    entries = []
    for driver in DRIVERS:
        disk_name = f"agent-rpc-{driver}-{arch}.tar.gz"
        kernel_name = f"build-kernel-{release_tag}-{driver}-{arch}.tar.gz"
        artifacts = {
            "disk": checked_artifact(dist, disk_name),
            "kernel": checked_artifact(dist, kernel_name),
        }
        if driver == "firecracker":
            artifacts["driver"] = "firecracker"
        entries.append(
            {
                "base": read_base(root),
                "arch": arch,
                "artifacts": {driver: artifacts},
                "program": None,
            }
        )
    output.write_text(json.dumps(entries, indent=2) + "\n", encoding="utf-8")


def merge_rows(inputs: list[Path], output: Path) -> None:
    entries = []
    for path in inputs:
        rows = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(rows, list):
            raise ValueError(f"native manifest is not an array: {path}")
        entries.extend(rows)

    observed = set()
    for entry in entries:
        arch = entry.get("arch")
        artifacts = entry.get("artifacts", {})
        if arch not in ARCHES or len(artifacts) != 1:
            raise ValueError("invalid native preset row")
        driver = next(iter(artifacts))
        if driver not in DRIVERS or (driver, arch) in observed:
            raise ValueError("duplicate or invalid native preset target")
        observed.add((driver, arch))
    expected = {(driver, arch) for driver in DRIVERS for arch in ARCHES}
    if observed != expected:
        missing = sorted(expected - observed)
        raise ValueError(f"native preset inputs are incomplete: {missing}")
    output.write_text(json.dumps(entries, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    create = commands.add_parser("create")
    create.add_argument("--root", type=Path, required=True)
    create.add_argument("--release-tag", required=True)
    create.add_argument("--arch", required=True)
    create.add_argument("--dist", type=Path, required=True)
    create.add_argument("--output", type=Path, required=True)
    merge = commands.add_parser("merge")
    merge.add_argument("--input", type=Path, action="append", required=True)
    merge.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        if args.command == "create":
            create_rows(args.root, args.release_tag, args.arch, args.dist, args.output)
        else:
            merge_rows(args.input, args.output)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"sandbox preset manifest: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
