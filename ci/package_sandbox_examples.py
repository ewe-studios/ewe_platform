#!/usr/bin/env python3
"""Package the two verified named host slave guides as one release asset."""

import gzip
import hashlib
import sys
import tarfile
from pathlib import Path

GUIDES = Path("backends/foundation_sandbox/docs/guides")
EXAMPLES = (
    "how-to-create-a-named-host-slave.md",
    "how-to-register-a-named-host-slave.md",
)
ARCHIVE = "sandbox-named-host-slave-examples.tar.gz"


def package(dist):
    archive = dist / ARCHIVE
    with archive.open("wb") as output, gzip.GzipFile(
        fileobj=output, filename="", mode="wb", mtime=0
    ) as compressed, tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for name in EXAMPLES:
            with (GUIDES / name).open("rb") as guide:
                member = tarfile.TarInfo(name)
                member.size = (GUIDES / name).stat().st_size
                if not member.size:
                    raise ValueError(f"Empty operator example: {name}")
                tar.addfile(member, guide)

    with tarfile.open(archive) as tar:
        if tar.getnames() != list(EXAMPLES):
            raise ValueError("The archive has an unexpected example list")
        for name in EXAMPLES:
            member = tar.extractfile(name)
            if member is None or member.read() != (GUIDES / name).read_bytes():
                raise ValueError(f"The archived example differs: {name}")

    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    (dist / f"{ARCHIVE}.sha256").write_text(f"{digest}  {ARCHIVE}\n", encoding="ascii")


if __name__ == "__main__":
    package(Path(sys.argv[1]))
