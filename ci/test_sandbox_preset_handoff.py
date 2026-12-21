"""Exercise the release workflow with local files and simulated build commands."""

import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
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

    def test_complete_release_uses_the_catalog_agent_image(self):
        proof = WORKFLOW.split("  sandbox-proof:\n", 1)[1].split("  publish:\n", 1)[0]
        self.assertIn("SANDBOX_PRESET_INPUTS: ${{ needs.sandbox-preset-inputs.result }}", proof)
        block = proof.split("          # Verify the installed agent preset", 1)[1].split("\n", 1)[1]
        block = textwrap.dedent(block.split('          if [[ -n "$jail_proof" ]]', 1)[0])
        script = 'set -euo pipefail; launch=(); sandbox() { printf "%s\\n" "$1" "$5"; }; ' + block
        catalog = self.dist / "sandbox-release-catalog.json"
        row = {"arch": "x86_64", "base": "ewe/agent-rpc:0.0.5", "artifacts": {"firecracker": {
            "disk": {"location": "agent-rpc-firecracker-x86_64.tar.gz"}
        }}}
        catalog.write_text(json.dumps({"version": 6, "presets": {"firecracker": [row]}}))
        env = dict(os.environ, catalog=str(catalog), SANDBOX_PRESET_INPUTS="success")
        result = subprocess.run(["bash", "-c", script], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.splitlines(), ["run", row["base"]])

        row["arch"] = "aarch64"
        catalog.write_text(json.dumps({"version": 6, "presets": {"firecracker": [row]}}))
        result = subprocess.run(["bash", "-c", script], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Expected one AMD64 Firecracker agent preset", result.stderr)
        self.assertEqual(result.stdout, "")

        env["SANDBOX_PRESET_INPUTS"] = "skipped"
        result = subprocess.run(["bash", "-c", script], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "")

    def test_agent_probe_checks_the_capabilities_reply(self):
        agent = self.root / "fake-agent"
        agent.write_text(f"#!{sys.executable}\n" + textwrap.dedent("""\
            import http.server
            import json
            import os
            from pathlib import Path
            import sys

            assert sys.argv[1:3] == ["serve", "--manifest"]
            manifest = json.loads(Path(sys.argv[3]).read_text())
            assert os.environ["RELEASE_PROBE_KEY"] == "local-release-fixture"
            assert manifest["token_policy"] == "loopback_plaintext"
            host, port = manifest["bind"].split(":")
            assert host == "127.0.0.1"

            class Handler(http.server.BaseHTTPRequestHandler):
                protocol_version = "HTTP/1.1"

                def do_POST(self):
                    assert self.path == "/ewe.agent_rpc.v1.AgentService/GetCapabilities"
                    assert self.headers["Connect-Protocol-Version"] == "1"
                    assert self.rfile.read(int(self.headers["Content-Length"])) == b"{}"
                    reply = json.dumps({"models": [{"name": os.environ["MODEL_NAME"]}]}).encode()
                    self.send_response(int(os.environ["STATUS"]))
                    self.send_header("Content-Length", str(len(reply)))
                    self.send_header("X-Probe-Name", '"name":"release-probe-model"')
                    self.end_headers()
                    self.wfile.write(reply)

            with http.server.HTTPServer((host, int(port)), Handler) as server:
                server.serve_forever()
        """))
        agent.chmod(0o700)
        script = ROOT / "ci/check_sandbox_preset_agent.sh"
        for status, name, expected in (
            ("200", "release-probe-model", "Installed agent returned release-probe-model."),
            ("200", "wrong-model", "The installed agent did not report the configured model."),
            ("500", "release-probe-model", "The installed agent did not return successful capabilities."),
        ):
            with self.subTest(status=status, name=name):
                with socket.socket() as listener:
                    listener.bind(("127.0.0.1", 0))
                    port = listener.getsockname()[1]
                env = dict(os.environ, TMPDIR=str(self.root), STATUS=status, MODEL_NAME=name)
                result = subprocess.run(
                    ["bash", script, agent, str(port)], capture_output=True, text=True, env=env, timeout=10
                )
                if status == "200" and name == "release-probe-model":
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertEqual(result.stdout.strip(), expected)
                else:
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(expected, result.stderr)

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
