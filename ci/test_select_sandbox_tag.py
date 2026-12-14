"""Test sandbox package label selection for release workflow runs."""

import re
from pathlib import Path
import subprocess
import sys
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "ci/select_sandbox_tag.py"
MANIFEST = ROOT / "backends/foundation_sandbox/Cargo.toml"
WORKFLOW = ROOT / ".github/workflows/release.yaml"
with MANIFEST.open("rb") as manifest_file:
    PACKAGE_TAG = f"agent_sandbox-v{tomllib.load(manifest_file)['package']['version']}"


def select_tag(event: str, ref_name: str, sandbox_only: str, candidate: str = ""):
    return subprocess.run(
        [
            sys.executable,
            str(SCRIPT),
            "--event", event,
            "--ref-name", ref_name,
            "--sandbox-only", sandbox_only,
            "--candidate", candidate,
            "--manifest", str(MANIFEST),
        ],
        capture_output=True,
        text=True,
        check=False,
    )


class SelectSandboxTag(unittest.TestCase):
    def test_candidate_matches_package_version(self):
        result = select_tag("workflow_dispatch", "feature/release", "true", PACKAGE_TAG)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"tag={PACKAGE_TAG}\n")

    def test_candidate_must_match_package_version(self):
        invalid_tag = "agent_sandbox-v0.0.0" if PACKAGE_TAG != "agent_sandbox-v0.0.0" else "agent_sandbox-v0.0.1"
        result = select_tag("workflow_dispatch", "feature/release", "true", invalid_tag)
        self.assertEqual(result.returncode, 2)
        self.assertIn("must match the package version", result.stderr)

    def test_candidate_must_have_the_release_label(self):
        result = select_tag("workflow_dispatch", "feature/release", "true", "not-a-release")
        self.assertEqual(result.returncode, 2)

    def test_candidate_requires_sandbox_only(self):
        result = select_tag("workflow_dispatch", "feature/release", "false", PACKAGE_TAG)
        self.assertEqual(result.returncode, 2)

    def test_empty_inputs_on_tag_push_keep_the_tag(self):
        result = select_tag("push", "agent_sandbox-v0.0.10", "")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "tag=agent_sandbox-v0.0.10\n")

    def test_manual_sandbox_run_keeps_the_rehearsal_default(self):
        result = select_tag("workflow_dispatch", "feature/release", "true")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "tag=agent_sandbox-v0.0.0\n")

    def test_manual_release_tag_ref_cannot_run_release_flow(self):
        result = select_tag("workflow_dispatch", "agent_sandbox-v0.0.10", "true", PACKAGE_TAG)
        self.assertEqual(result.returncode, 2)
        self.assertIn("Manual dispatch from a sandbox release tag is disabled", result.stderr)

    def test_manual_dispatch_never_runs_the_publish_job(self):
        workflow = WORKFLOW.read_text()
        publish = re.search(r"(?ms)^  publish:\n(.*)$", workflow)
        self.assertIsNotNone(publish)
        self.assertIn("github.event_name != 'workflow_dispatch'", publish.group(1))


if __name__ == "__main__":
    unittest.main()
