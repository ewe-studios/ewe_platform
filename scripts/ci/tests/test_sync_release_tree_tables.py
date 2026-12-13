"""The release sync rewrites target-gated dependency tables too (issue #873).

The first sync script rewrote inline tables and plain dependency tables only.
Three Firecracker consumers keep `foundation_netio` in a
`[target.'cfg(...)'.dependencies.X]` table, and the script left them stale
without a word, because its check mode looked only at inline tables.
"""

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
SCRIPT = REPO / "scripts" / "ci" / "sync_release_tree.py"

TABLE = """[package]
name = "foundation_vectors"
version = "0.0.7"

[target.'cfg(not(target_family = "wasm"))'.dependencies.foundation_netio]
path = "../foundation_netio"
version = "0.0.18"

[target."cfg(unix)".dependencies.foundation_netio]
path = "../foundation_netio"
version = "0.0.18"
features = ["wasm-fetch"]
"""


def load_script():
    spec = importlib.util.spec_from_file_location("sync_tree_under_test", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


class TargetTableSyncTest(unittest.TestCase):
    def test_check_reports_a_stale_target_table(self):
        script = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "foundation_vectors").mkdir()
            manifest = root / "foundation_vectors" / "Cargo.toml"
            manifest.write_text(TABLE)
            stale = script.stale_paths(root, {"foundation_netio": "0.0.19"})
            self.assertEqual(len(stale), 2, stale)
            self.assertTrue(all("foundation_netio" in line for line in stale))
            self.assertTrue(any("dependencies.foundation_netio" in line for line in stale))

    def test_sync_rewrites_target_tables_and_keeps_the_headers(self):
        script = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "foundation_vectors").mkdir()
            manifest = root / "foundation_vectors" / "Cargo.toml"
            manifest.write_text(TABLE)
            updated = script.sync_manifest(manifest, {"foundation_netio": "0.0.19"})
            self.assertNotEqual(updated, "")
            manifest.write_text(updated)
            text = manifest.read_text()
            self.assertEqual(text.count('version = "0.0.19"'), 2, text)
            self.assertIn("[target.'cfg(not(target_family = \"wasm\"))'.dependencies.foundation_netio]", text)
            self.assertIn('[target."cfg(unix)".dependencies.foundation_netio]', text)
            self.assertIn('features = ["wasm-fetch"]', text)
            self.assertEqual(script.stale_paths(root, {"foundation_netio": "0.0.19"}), [])


class WorktreeRootSyncTest(unittest.TestCase):
    """A checkout under `.worktrees` must still sync its nested path pins.

    The walker skipped a manifest when any part of its *absolute* path was a
    skip name. Every file under a worktree has `.worktrees` in that path, so a
    worktree run found no manifests, left the nested pins stale, and the
    lockfile refresh failed with a version-pin error (issue #1525).
    """

    def test_a_worktree_root_still_finds_and_syncs_its_manifests(self):
        script = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / ".worktrees" / "release-pins"
            crate = root / "backends" / "foundation_toolings" / "examples" / "devbinary"
            crate.mkdir(parents=True)
            manifest = crate / "Cargo.toml"
            manifest.write_text(
                '[package]\nname = "devbinary"\nversion = "0.1.0"\n\n'
                "[dependencies]\n"
                'foundation_toolings = { path = "../..", '
                'version = "0.0.12" }\n'
            )
            versions = {"foundation_toolings": "0.0.13"}

            self.assertEqual(list(script.manifests(root)), [manifest])
            stale = script.stale_paths(root, versions)
            self.assertEqual(len(stale), 1, stale)
            self.assertIn("foundation_toolings 0.0.12 -> 0.0.13", stale[0])

            updated = script.sync_manifest(manifest, versions)
            self.assertIn('version = "0.0.13"', updated)
            manifest.write_text(updated)
            self.assertEqual(script.stale_paths(root, versions), [])


if __name__ == "__main__":
    unittest.main()
