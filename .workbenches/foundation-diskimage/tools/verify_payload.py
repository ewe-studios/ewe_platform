#!/usr/bin/env python3
"""Check all file contents in the fixed archive against an ext4 image."""

import argparse
from hashlib import file_digest
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory


FIXTURE_SHA256 = "7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d"
FIXTURE_DIRECTORY = "usr/local/share/import-proof"


def verify(archive_path, image_path, scratch, debugfs):
    """Compare each file extracted by the independent reader."""
    with archive_path.open("rb") as source:
        digest = file_digest(source, "sha256").hexdigest()
    if digest != FIXTURE_SHA256:
        raise ValueError("the archive does not match the fixed comparison input")

    with TemporaryDirectory(dir=scratch.resolve()) as path:
        if any(character in path for character in '"\n\r'):
            raise ValueError("the scratch path contains a debugfs command delimiter")
        files = Path(path)
        members = inspect_directory(debugfs, image_path)
        commands = files / "debugfs.commands"
        commands.write_text(
            "".join(f'dump /{FIXTURE_DIRECTORY}/{name} "{files / name}"\n' for name in members),
            encoding="utf8",
        )
        subprocess.run(
            [debugfs, "-f", str(commands), str(image_path)],
            stdout=subprocess.DEVNULL,
            check=True,
        )

        with tarfile.open(archive_path, "r|") as archive:
            for member in archive:
                parent, name = member.name.rsplit("/", 1)
                expected = (member.uid, member.gid, member.mode, member.size)
                if parent != FIXTURE_DIRECTORY or not member.isfile() or members.pop(name) != expected:
                    raise ValueError(f"metadata differs: {member.name}")
                with archive.extractfile(member) as source, (files / name).open("rb") as actual:
                    if file_digest(source, "sha256").digest() != file_digest(actual, "sha256").digest():
                        raise ValueError(f"payload differs: {member.name}")
        if members:
            raise ValueError(f"unexpected files in the image: {sorted(members)}")
    print("143 file digests match")


def inspect_directory(debugfs, image):
    """Read a bounded list of the expected regular-file metadata."""
    entries = {}
    with subprocess.Popen(
        [debugfs, "-R", f"ls -p /{FIXTURE_DIRECTORY}", str(image)],
        stdout=subprocess.PIPE,
        text=True,
    ) as child:
        for row in child.stdout:
            if not row.strip():
                continue
            _, _, mode, uid, gid, name, size, _ = row.strip().split("/")
            if name in {".", ".."}:
                continue
            if len(entries) >= 143 or len(name) != 9 or name[:6] != "block-" or not name[6:].isascii() or not name[6:].isdigit():
                raise ValueError(f"unexpected image entry: {name}")
            kind_and_mode = int(mode, 8)
            if kind_and_mode & 0o170000 != 0o100000 or name in entries:
                raise ValueError(f"invalid file entry: {name}")
            entries[name] = (int(uid), int(gid), kind_and_mode & 0o7777, int(size))
        if child.wait() != 0 or len(entries) != 143:
            raise ValueError("expected exactly 143 files in the fixture directory")
    return entries


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("image", type=Path)
    parser.add_argument("scratch", type=Path)
    parser.add_argument("--debugfs", default="debugfs")
    args = parser.parse_args()
    verify(args.archive, args.image, args.scratch, args.debugfs)


if __name__ == "__main__":
    main()
