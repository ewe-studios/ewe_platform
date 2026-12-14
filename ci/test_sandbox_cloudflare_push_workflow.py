#!/usr/bin/env python3
"""Check that Cloudflare image publication stays isolated to approved tag runs."""

from __future__ import annotations

from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/release.yaml"


def job_block(workflow: str, name: str) -> str:
    match = re.search(
        rf"(?ms)^  {re.escape(name)}:\n(.*?)(?=^  [a-z][a-z0-9-]*:\n|\Z)",
        workflow,
    )
    if match is None:
        raise AssertionError(f"workflow job {name!r} is missing")
    return match.group(1)


class CloudflarePushWorkflowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.workflow = WORKFLOW.read_text(encoding="utf-8")

    def test_cloudflare_login_is_only_in_tag_protected_job(self) -> None:
        producer = job_block(self.workflow, "sandbox-preset-native")
        publisher = job_block(self.workflow, "sandbox-preset-worker-image")

        self.assertNotIn("CLOUDFLARE_API_TOKEN", self.workflow)
        self.assertNotIn("CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL", producer)
        self.assertIn(
            "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/agent_sandbox-v')",
            publisher,
        )
        self.assertIn("name: sandbox-image-push", publisher)
        self.assertIn("secrets.CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL", publisher)
        self.assertIn("vars.SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY", publisher)
        self.assertNotIn("SANDBOX_PRESET_CLOUDFLARE_STAGING_REPOSITORY", self.workflow)
        self.assertIn("actions: read", publisher)
        self.assertIn("contents: read", publisher)

    def test_image_build_has_no_registry_login_or_push(self) -> None:
        producer = job_block(self.workflow, "sandbox-preset-native")
        self.assertIn("Build the Cloudflare Worker container image without credentials", producer)
        self.assertIn("docker save --output", producer)
        self.assertNotIn("wrangler containers build", producer)
        self.assertNotIn("CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL", producer)

    def test_native_preset_installs_pinned_protoc_for_both_architectures(self) -> None:
        producer = job_block(self.workflow, "sandbox-preset-native")
        installer = (ROOT / "ci/install-pinned-protoc.sh").read_text(encoding="utf-8")
        lock = (ROOT / "mise.lock").read_text(encoding="utf-8")

        self.assertIn("Install the pinned Protocol Buffers compiler", producer)
        self.assertIn("run: bash ci/install-pinned-protoc.sh", producer)
        self.assertIn(
            'Linux-aarch64) asset="linux-aarch_64"; sha="8b8f18bd2b30346efbc698dd5a73dd7c805f3ef8380f6dfc95c768f3f1852f6a"',
            installer,
        )
        self.assertIn("8b8f18bd2b30346efbc698dd5a73dd7c805f3ef8380f6dfc95c768f3f1852f6a", lock)

    def test_push_destination_and_catalog_are_restricted(self) -> None:
        workflow = self.workflow
        producer = job_block(workflow, "sandbox-preset-native")
        publisher = job_block(workflow, "sandbox-preset-worker-image")
        inputs = job_block(workflow, "sandbox-preset-inputs")

        self.assertIn(
            r"registry\.cloudflare\.com/[a-f0-9]{32}/agent-rpc-worker$",
            publisher,
        )
        self.assertIn("vars.SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY", inputs)
        self.assertIn("sandbox-preset-worker-image", inputs)
        self.assertNotIn("inputs.sandbox_only", inputs)
        self.assertIn("name: sandbox-preset-cloudflare-image-ref", publisher)
        image_tag = 'image_tag="preset-${GITHUB_SHA:0:12}-${GITHUB_RUN_ID}-${GITHUB_RUN_ATTEMPT}"'
        self.assertIn(image_tag, publisher)
        self.assertIn(image_tag, producer)


if __name__ == "__main__":
    unittest.main()
