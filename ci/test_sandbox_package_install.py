"""Verify local package install, update and preservation after an invalid package."""

import hashlib
import io
import os
from pathlib import Path
import platform
import subprocess
import tarfile
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
INSTALLER = ROOT / "scripts/sandbox/install-release.sh"
NAMES = (
    "bin/ewe_sandbox",
    "bin/agent-sandbox-krun",
    "lib/ewe-sandbox/libkrun.so.1",
    "lib/ewe-sandbox/libkrunfw.so.5",
    "LICENSE.firecracker",
    "NOTICE.firecracker",
    "THIRD-PARTY.firecracker",
    "LICENSE.vmm-sys-util",
    "LICENSE.libkrun",
    "COPYRIGHT.libkrunfw",
)


def write_archive(folder, tag, target, *, invalid_member=False):
    name = f"agent_sandbox-{tag}-{target}"
    archive = folder / f"{name}.tar.gz"
    with tarfile.open(archive, "w:gz") as tar:
        manifest = []
        for member in NAMES:
            data = f"{tag} {member}\n".encode()
            manifest.append(f"{hashlib.sha256(data).hexdigest()}  {member}\n")
            entry = tarfile.TarInfo(f"{name}/{member}")
            entry.size = len(data)
            tar.addfile(entry, io.BytesIO(data))
        data = "".join(manifest).encode()
        entry = tarfile.TarInfo(f"{name}/SHA256SUMS")
        entry.size = len(data)
        tar.addfile(entry, io.BytesIO(data))
        if invalid_member:
            entry = tarfile.TarInfo(f"{name}/unexpected")
            entry.type = tarfile.SYMTYPE
            entry.linkname = "../bin/ewe_sandbox"
            tar.addfile(entry)
    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    archive.with_suffix(".gz.sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii")
    return archive


@unittest.skipUnless(platform.system() == "Linux" and os.geteuid() != 0,
                     "the fixture tests an ordinary Linux account")
class PackageInstall(unittest.TestCase):
    def test_single_executable_archive_keeps_the_legacy_install(self):
        with tempfile.TemporaryDirectory() as scratch:
            folder = Path(scratch)
            bin_dir = folder / "bin"
            target = f"{platform.machine()}-unknown-linux-gnu"
            tag = "agent_sandbox-v0.0.8"
            name = f"agent_sandbox-{tag}-{target}"
            archive = folder / f"{name}.tar.gz"
            data = b"legacy binary"
            with tarfile.open(archive, "w:gz") as tar:
                member = tarfile.TarInfo(f"{name}/agent_sandbox")
                member.size = len(data)
                tar.addfile(member, io.BytesIO(data))
            with archive.open("rb") as source:
                digest = hashlib.file_digest(source, "sha256").hexdigest()
            archive.with_suffix(".gz.sha256").write_text(
                f"{digest}  {archive.name}\n", encoding="ascii",
            )
            result = subprocess.run(
                ["bash", str(INSTALLER), "--tag", tag, "--archive", str(archive),
                 "--bin-dir", str(bin_dir), "--download-only"],
                env={**os.environ, "HOME": scratch, "SHELL": "/bin/bash"},
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            command = bin_dir / "ewe_sandbox"
            self.assertFalse(command.is_symlink())
            self.assertEqual(command.read_bytes(), data)

    def test_version_update_keeps_old_executable_and_rejects_damaged_packages(self):
        with tempfile.TemporaryDirectory() as scratch:
            folder = Path(scratch)
            bin_dir = folder / "bin"
            versions = folder / "versions"
            target = f"{platform.machine()}-unknown-linux-gnu"

            def install(version, **kwargs):
                tag = f"agent_sandbox-v0.0.{version}"
                archive = write_archive(folder, tag, target, **kwargs)
                return tag, archive

            def run(tag, archive):
                return subprocess.run(
                    ["bash", str(INSTALLER), "--tag", tag, "--archive", str(archive),
                     "--bin-dir", str(bin_dir), "--package-dir", str(versions), "--download-only"],
                    env={**os.environ, "HOME": scratch, "SHELL": "/bin/bash"},
                    capture_output=True, text=True, check=False,
                )

            command = bin_dir / "ewe_sandbox"
            first = install(1)
            result = run(*first)
            self.assertEqual(result.returncode, 0, result.stderr)
            before = command.resolve(strict=True)
            self.assertEqual(before, versions / first[0] / "bin/ewe_sandbox")
            self.assertEqual(run(*first).returncode, 0)
            second = install(2)
            result = run(*second)
            self.assertEqual(result.returncode, 0, result.stderr)
            current = command.resolve(strict=True)
            self.assertEqual(current, versions / second[0] / "bin/ewe_sandbox")
            self.assertTrue(before.is_file())
            result = run(*install(3, invalid_member=True))
            self.assertIn("Unexpected member", result.stderr)
            broken = install(4)
            with broken[1].open("ab") as archive:
                archive.write(b"changed")
            result = run(*broken)
            self.assertIn("checksum mismatch", result.stderr)
            self.assertEqual(command.resolve(strict=True), current)
            self.assertEqual(len(list(versions.iterdir())), 2)


if __name__ == "__main__":
    unittest.main()
