"""Exercise the release workflow with local files and simulated build commands."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import textwrap
import unittest


ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = (ROOT / ".github/workflows/release.yaml").read_text()
STAGE = ROOT / "ci/stage_sandbox_preset_disks.sh"


class PresetHandoffTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(dir=ROOT)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        (self.root / "ci").symlink_to(ROOT / "ci")
        self.inputs = self.root / "preset-inputs"
        self.archives = self.inputs / "archives"
        self.archives.mkdir(parents=True)
        self.dist = self.root / "dist"
        self.dist.mkdir()
        self.producer = self.root / "producer"
        self.producer.mkdir()
        for name in ["agent-rpc-worker.tar.gz", "agent-rpc-worker.tar.gz.sha256"]:
            (self.producer / name).write_text("worker")
            (self.dist / name).write_text("separate download")
        for driver in ("libkrun", "firecracker"):
            for arch in ("x86_64", "aarch64"):
                for suffix in ("", ".sha256"):
                    (self.producer / f"agent-rpc-{driver}-{arch}.tar.gz{suffix}").write_text("disk")
        self.assertIn("bash ci/stage_sandbox_preset_disks.sh dist preset-inputs/archives", WORKFLOW)
        subprocess.run(["bash", STAGE, self.producer, self.archives], check=True)
        (self.inputs / "source.json").write_text('{"source_commit":"abc","release_tag":"tag"}\n')
        (self.inputs / "presets.json").write_text("verified")
        for name in ("docker-image-ref.txt", "cloudflare-image-ref.txt"):
            (self.inputs / name).write_text("reference")

    def catalog(self):
        block = WORKFLOW.split("  sandbox-catalog:\n", 1)[1]
        block = block.split("          ci=(cargo", 1)[1].split("\n", 1)[1]
        block = textwrap.dedent(block.split("      - name: Keep the verified", 1)[0])
        block = block.replace("${{ needs.sandbox-preset-inputs.result }}", "success")
        block = block.replace("${{ inputs.sandbox_only }}", "false")
        commands = """
            simulate() {
              case "$1" in
                sandbox-preset-manifest) printf verified > "$RUNNER_TEMP/verified-presets.json" ;;
                sandbox-release-catalog) test "$6" = --preset-manifest ;;
                attach-binaries) test "$2" = --verify-sandbox ;;
                *) exit 2 ;;
              esac
            }
            ci=(simulate)
        """
        return subprocess.run(
            ["bash", "-c", commands + block], cwd=self.root, capture_output=True, text=True,
            env=dict(os.environ, GITHUB_SHA="abc", SANDBOX_TAG="tag", RUNNER_TEMP=str(self.root),
                     GITHUB_STEP_SUMMARY="summary"),
        )

    def test_docker_index_uses_both_build_digests(self):
        repository = "docker.io/example/preset"
        block = WORKFLOW.split("          images=()", 1)[1].split("          docker buildx imagetools inspect", 1)[0]
        script = 'set -eu; docker() { printf "%s\\n" "$@"; }; images=(); ' + block
        env = dict(os.environ, RUNNER_TEMP=str(self.root), DOCKER_REPOSITORY=repository, image_tag="test")
        refs = []
        for arch, digit in (("x86_64", "1"), ("aarch64", "2")):
            directory = self.root / f"native-{arch}"
            directory.mkdir()
            path = directory / f"docker-image-{arch}.txt"
            refs.append(f"{repository}@sha256:" + digit * 64)
            path.write_text(refs[-1] + "\n")
        result = subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True, check=True)
        self.assertEqual(result.stdout.splitlines()[-2:], refs)
        for invalid in ("another/repository@sha256:" + "3" * 64, repository + "@sha256:123", None):
            if invalid is None:
                path.unlink()
            else:
                path.write_text(invalid)
            result = subprocess.run(["bash", "-c", script], env=env, capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn(b"buildx", result.stdout)

    def test_docker_index_matches_both_producer_digests(self):
        repository = "docker.io/example/preset"
        block = WORKFLOW.split("          images=()", 1)[1].split("      - name:", 1)[0]
        script = textwrap.dedent("""
            set -euo pipefail
            docker() {
              if [[ "$3" == inspect ]]; then cat "$RUNNER_TEMP/index.json"; fi
            }
            images=()
        """) + textwrap.dedent(block)
        env = dict(os.environ, RUNNER_TEMP=str(self.root), DOCKER_REPOSITORY=repository,
                   image_tag="test", GITHUB_OUTPUT=str(self.root / "output"))
        descriptors = []
        for arch, oci_arch, digit in (("x86_64", "amd64", "1"), ("aarch64", "arm64", "2")):
            directory = self.root / f"native-{arch}"
            directory.mkdir()
            digest = "sha256:" + digit * 64
            (directory / f"docker-image-{arch}.txt").write_text(f"{repository}@{digest}\n")
            descriptors.append({"platform": {"os": "linux", "architecture": oci_arch}, "digest": digest})
        index_path = self.root / "index.json"
        index_path.write_text(json.dumps({"manifests": descriptors}))
        result = subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        expected = hashlib.sha256(index_path.read_bytes()).hexdigest()
        self.assertEqual((self.root / "output").read_text(), f"docker_image={repository}@sha256:{expected}\n")

        (self.root / "output").unlink()
        descriptors[1]["digest"] = "sha256:" + "3" * 64
        index_path.write_text(json.dumps({"manifests": descriptors}))
        result = subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("producer digests", result.stderr)
        self.assertFalse((self.root / "output").exists())

    def test_four_disks_and_separate_worker(self):
        self.assertEqual(len(list(self.archives.iterdir())), 8)
        result = self.catalog()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(list(self.dist.iterdir())), 10)
        self.assertEqual((self.dist / "agent-rpc-worker.tar.gz").read_text(), "separate download")
        self.assertIn("Verified complete", (self.root / "summary").read_text())

    def test_missing_files_stop_catalog(self):
        for path in [*self.archives.iterdir(), *self.inputs.glob("*.txt"), *self.inputs.glob("*.json")]:
            with self.subTest(path=path.name):
                value = path.read_bytes()
                path.unlink()
                result = self.catalog()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(path.name, result.stderr)
                self.assertFalse((self.root / "summary").exists())
                path.write_bytes(value)
                for disk in self.dist.glob("agent-rpc-*-*.tar.gz*"):
                    disk.unlink()

    def test_stale_source_stops_catalog(self):
        (self.inputs / "source.json").write_text("{}")
        self.assertNotEqual(self.catalog().returncode, 0)
        self.assertFalse((self.root / "summary").exists())

    def test_changed_manifest_stops_catalog(self):
        (self.inputs / "presets.json").write_text("different")
        self.assertNotEqual(self.catalog().returncode, 0)
        self.assertFalse((self.root / "summary").exists())


if __name__ == "__main__":
    unittest.main()
