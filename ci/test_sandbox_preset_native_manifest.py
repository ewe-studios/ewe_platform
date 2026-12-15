#!/usr/bin/env python3
"""Tests for the four native agent preset rows."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("sandbox_preset_native_manifest.py")
SPEC = importlib.util.spec_from_file_location("sandbox_preset_native_manifest", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
manifest = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(manifest)


class NativePresetManifestTests(unittest.TestCase):
    def write_artifact(self, directory: Path, name: str, contents: bytes) -> None:
        path = directory / name
        path.write_bytes(contents)
        (directory / f"{name}.sha256").write_text(
            f"{manifest.sha256(path)}  {name}\n", encoding="ascii"
        )

    def test_merges_four_architecture_and_driver_rows(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dist = root / "dist"
            dist.mkdir()
            inputs = []
            for arch in manifest.ARCHES:
                for driver in manifest.DRIVERS:
                    self.write_artifact(dist, f"agent-rpc-{driver}-{arch}.tar.gz", b"disk")
                    self.write_artifact(
                        dist,
                        f"build-kernel-agent_sandbox-v1.2.3-{driver}-{arch}.tar.gz",
                        b"kernel",
                    )
                output = root / f"native-{arch}.json"
                manifest.create_rows(
                    root=Path(__file__).parents[1],
                    release_tag="agent_sandbox-v1.2.3",
                    arch=arch,
                    dist=dist,
                    output=output,
                )
                inputs.append(output)

            combined = root / "native.json"
            manifest.merge_rows(inputs, combined)
            entries = json.loads(combined.read_text(encoding="utf-8"))
            self.assertEqual(len(entries), 4)
            self.assertEqual(
                {(entry["artifacts"].keys().__iter__().__next__(), entry["arch"]) for entry in entries},
                {(driver, arch) for driver in manifest.DRIVERS for arch in manifest.ARCHES},
            )

    def test_rejects_bad_archive_checksum(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for driver in manifest.DRIVERS:
                disk = root / f"agent-rpc-{driver}-x86_64.tar.gz"
                disk.write_bytes(b"disk")
                (root / f"{disk.name}.sha256").write_text("0" * 64 + "  " + disk.name + "\n")
                kernel = root / f"build-kernel-agent_sandbox-v1.2.3-{driver}-x86_64.tar.gz"
                self.write_artifact(root, kernel.name, b"kernel")

            with self.assertRaisesRegex(ValueError, "checksum differs"):
                manifest.create_rows(
                    root=Path(__file__).parents[1],
                    release_tag="agent_sandbox-v1.2.3",
                    arch="x86_64",
                    dist=root,
                    output=root / "native.json",
                )

    def test_rejects_incomplete_matrix(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            rows = root / "rows.json"
            rows.write_text("[]", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "incomplete"):
                manifest.merge_rows([rows], root / "merged.json")


if __name__ == "__main__":
    unittest.main()
