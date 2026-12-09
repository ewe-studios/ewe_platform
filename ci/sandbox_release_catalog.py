#!/usr/bin/env python3
"""Create the catalog for a complete sandbox release."""

import argparse
import hashlib
import json
import re
from pathlib import Path

ARCHITECTURES = ("x86_64", "aarch64")
DRIVERS = ("firecracker", "libkrun")
CATALOG_NAME = "sandbox-release-catalog.json"


def checked_archive(directory, name):
    archive = directory / name
    checksum = directory / (name + ".sha256")
    with archive.open("rb") as file:
        digest = hashlib.file_digest(file, "sha256").hexdigest()
    if checksum.read_text(encoding="ascii") != f"{digest}  {name}\n":
        raise ValueError(f"Invalid checksum for {name}.")
    return {"file": name, "sha256": digest}


def write_catalog(directory, release_tag):
    if not re.fullmatch(r"agent_sandbox-v[0-9]+\.[0-9]+\.[0-9]+", release_tag):
        raise ValueError("Use a stable sandbox release tag.")
    guests = [
        {
            "arch": arch,
            **checked_archive(directory, f"linux-build-{release_tag}-{arch}.tar.gz"),
        }
        for arch in ARCHITECTURES
    ]
    kernels = [
        {
            "driver": driver,
            "arch": arch,
            **checked_archive(
                directory, f"build-kernel-{release_tag}-{driver}-{arch}.tar.gz"
            ),
        }
        for driver in DRIVERS
        for arch in ARCHITECTURES
    ]
    catalog = {
        "version": 1,
        "release_tag": release_tag,
        "guests": guests,
        "kernels": kernels,
    }
    body = (json.dumps(catalog, indent=2) + "\n").encode()
    digest = hashlib.sha256(body).hexdigest()
    (directory / CATALOG_NAME).write_bytes(body)
    (directory / (CATALOG_NAME + ".sha256")).write_text(
        f"{digest}  {CATALOG_NAME}\n", encoding="ascii"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("tag")
    args = parser.parse_args()
    try:
        write_catalog(args.directory, args.tag)
    except (OSError, ValueError) as error:
        parser.exit(1, f"Cannot write the sandbox release catalog. {error}\n")


if __name__ == "__main__":
    main()
