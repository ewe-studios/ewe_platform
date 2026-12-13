"""Verify the ordinary private firmware install using a signed local release.

Build the operator with the images and testing features and static libkrun.
Use ../../docs/guides/how-to-install-staged-release-artifacts.md for supported
hosts, boot prerequisites, and cleanup.
The fixture uses a temporary signing key and a loopback release endpoint.
"""

import argparse
import hashlib
import http.server
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import tempfile
import threading
from urllib.parse import urlsplit


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


class ReleaseFixture:
    def __init__(self, root, target, firmware, openssl):
        self.root = root
        self.target = target
        self.firmware = firmware
        self.openssl = openssl
        self.visible = []
        self.requests = []
        self.online = True
        self.paused_archive = None
        self.download_started = threading.Event()
        self.resume_download = threading.Event()
        self.private = root / "signing.pem"
        self.public = root / "signing.pub"
        self.openssl_run("genpkey", "-algorithm", "ML-DSA-65", "-out", self.private)
        self.openssl_run("pkey", "-in", self.private, "-pubout", "-out", self.public)
        der = self.openssl_run("pkey", "-pubin", "-in", self.public, "-outform", "DER")
        self.key_id = hashlib.sha256(der.stdout).hexdigest()

    def openssl_run(self, *args):
        return subprocess.run([self.openssl, *args], check=True, capture_output=True)

    def archive(self, tag, abi, invalid_signature=False):
        name = f"agent_sandbox-{tag}-{self.target}"
        downloads = self.root / "download" / tag
        downloads.mkdir(parents=True)
        tree = downloads / name
        libraries = tree / "lib/ewe-sandbox"
        libraries.mkdir(parents=True)
        (tree / "bin").mkdir()
        placeholder = tree / "bin/ewe_sandbox"
        placeholder.write_text("#!/bin/sh\nexit 93\n")
        placeholder.chmod(0o755)
        shutil.copyfile(self.firmware, libraries / self.firmware.name)
        metadata = libraries / "runtime.toml"
        metadata.write_text(f'mode = "static"\nfirmware_abi = {abi}\n')
        members = [placeholder, libraries / self.firmware.name, metadata]
        (tree / "SHA256SUMS").write_text("".join(
            f"{digest(path)}  {path.relative_to(tree)}\n" for path in members
        ))
        archive = downloads / f"{name}.tar.gz"
        with tarfile.open(archive, "w:gz", compresslevel=1) as stream:
            stream.add(tree, arcname=name)
        shutil.rmtree(tree)
        manifest = downloads / "operator-release.json"
        manifest.write_text(json.dumps({
            "schema_version": 1,
            "signature_algorithm": "ML-DSA-65",
            "key_id": self.key_id,
            "tag": tag,
            "assets": [{"name": archive.name, "size": archive.stat().st_size, "sha256": digest(archive)}],
        }) + "\n")
        signature = downloads / "operator-release.json.sig"
        self.openssl_run(
            "pkeyutl", "-sign", "-rawin", "-inkey", self.private,
            "-in", manifest, "-out", signature,
        )
        if invalid_signature:
            data = signature.read_bytes()
            signature.write_bytes(bytes([data[0] ^ 1]) + data[1:])
        return {
            "tag_name": tag,
            "draft": False,
            "prerelease": False,
            "assets": [{"name": path.name} for path in (archive, manifest, signature)],
        }

    def http_server(self):
        fixture = self

        class Handler(http.server.SimpleHTTPRequestHandler):
            def __init__(self, *args, **kwargs):
                super().__init__(*args, directory=fixture.root, **kwargs)

            def do_GET(self):
                path = urlsplit(self.path).path
                fixture.requests.append(path)
                if not fixture.online:
                    self.send_error(503)
                elif path == "/releases":
                    body = json.dumps(fixture.visible).encode()
                    self.send_response(200)
                    self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                elif path == fixture.paused_archive:
                    archive = fixture.root / path.removeprefix("/")
                    with archive.open("rb") as source:
                        self.send_response(200)
                        self.send_header("Content-Length", str(archive.stat().st_size))
                        self.end_headers()
                        self.wfile.write(source.read(4096))
                        self.wfile.flush()
                        fixture.download_started.set()
                        if fixture.resume_download.wait(45):
                            try:
                                shutil.copyfileobj(source, self.wfile)
                            except (BrokenPipeError, ConnectionResetError):
                                pass
                elif path.startswith("/download/"):
                    super().do_GET()
                else:
                    self.send_error(404)

            def log_message(self, _format, *_args):
                pass

        return http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)


def exercise(operator, firmware, openssl, temporary, guest_assets, guest_tag):
    arch = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[platform.machine()]
    suffix = {"Linux": "unknown-linux-gnu", "Darwin": "apple-darwin"}[platform.system()]
    root = Path(temporary)
    fixture = ReleaseFixture(root, f"{arch}-{suffix}", firmware, openssl)
    initial = fixture.archive("agent_sandbox-v91.0.0", 5)
    update = fixture.archive("agent_sandbox-v91.1.0", 5)
    incompatible = fixture.archive("agent_sandbox-v91.2.0", 999)
    invalid = fixture.archive("agent_sandbox-v91.3.0", 5, invalid_signature=True)
    fixture.visible = [initial]
    if guest_assets is not None:
        shutil.copytree(guest_assets, root / "download" / guest_tag)
    home = root / "home"
    home.mkdir()
    standalone = root / "ewe_sandbox"
    shutil.copy2(operator, standalone)
    stable_hash = digest(standalone)
    infra = home / ".config/ewe_sandbox/infra"
    pointer = infra / "libkrun-current"

    with fixture.http_server() as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        env = {
            "HOME": str(home),
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "EWE_TEST_RUNTIME_RELEASE": f"http://127.0.0.1:{server.server_port}",
            "EWE_TEST_RUNTIME_RELEASE_KEY": fixture.public.read_text(encoding="ascii"),
        }
        if guest_assets is not None:
            env["EWE_TEST_RUNTIME_GUEST_ASSETS"] = "1"

        def run(*args, success=True):
            completed = subprocess.run(
                [standalone, *args], cwd=home, env=env, stdin=subprocess.DEVNULL,
                capture_output=True, text=True, timeout=600,
            )
            output = completed.stdout + completed.stderr
            print(f"{' '.join(args)} returned {completed.returncode}\n{output}", flush=True)
            assert (completed.returncode == 0) == success, output
            return output

        def installed():
            generation = infra / pointer.read_text()
            receipt = json.loads((generation / "repair/operator-runtime.json").read_text())
            assert not (generation / "runtime/bin").exists()
            assert digest(standalone) == stable_hash
            return generation, receipt["tag"]

        def boot():
            output = run("run", "--driver", "libkrun", "--image", "ewe/alpine:3.22.8", "--", "/bin/echo", "ready")
            assert "ready" in output.splitlines()

        try:
            assert not infra.exists()
            run("install")
            first = installed()
            assert first[1] == initial["tag_name"]
            if guest_assets is not None:
                assert f"/download/{guest_tag}/sandbox-release-catalog.json.sha256" in fixture.requests
            archive_requests = sum(path.endswith(".tar.gz") for path in fixture.requests)
            run("install")
            assert installed() == first
            assert sum(path.endswith(".tar.gz") for path in fixture.requests) == archive_requests
            report = run("doctor", "--driver", "libkrun")
            assert str(standalone) in report and "statically linked libkrun" in report
            boot()

            fixture.visible = [initial, update]
            fixture.paused_archive = f"/download/{update['tag_name']}/{update['assets'][0]['name']}"
            process = subprocess.Popen(
                [standalone, "install"], cwd=home, env=env, stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
            try:
                assert fixture.download_started.wait(45), "the newer archive did not start downloading"
                assert installed() == first
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=30)
                fixture.resume_download.set()
                fixture.paused_archive = None
            assert installed() == first
            boot()

            fixture.visible = [incompatible, initial, update]
            run("install")
            upgraded = installed()
            assert upgraded[1] == update["tag_name"] and upgraded[0] != first[0]

            fixture.visible = [invalid, update, initial]
            output = run("install", "--driver", "libkrun", success=False)
            assert "signature did not verify" in output
            assert installed() == upgraded
            boot()

            fixture.online = False
            previous_requests = len(fixture.requests)
            missing = upgraded[0] / "runtime/lib/ewe-sandbox" / firmware.name
            missing.unlink()
            assert str(missing) in run("doctor", "--driver", "libkrun", success=False)
            run("install", "--driver", "libkrun")
            repaired = installed()
            assert repaired[1] == update["tag_name"] and repaired[0] != upgraded[0]
            assert (repaired[0] / "runtime/lib/ewe-sandbox" / firmware.name).is_file()
            boot()
            if guest_assets is not None:
                repair_requests = fixture.requests[previous_requests:]
                assert "/releases" in repair_requests
                assert not any(path.startswith(f"/download/{guest_tag}/") for path in repair_requests)
        finally:
            server.shutdown()
            thread.join()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--operator", required=True, type=Path)
    parser.add_argument("--firmware", required=True, type=Path)
    parser.add_argument("--openssl", default="openssl")
    parser.add_argument("--scratch", type=Path)
    parser.add_argument("--guest-assets", type=Path)
    parser.add_argument("--guest-tag", default="agent_sandbox-v0.0.9")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ewe-runtime-download-", dir=args.scratch) as temporary:
        exercise(
            args.operator.resolve(), args.firmware.resolve(), args.openssl,
            temporary, args.guest_assets, args.guest_tag,
        )


if __name__ == "__main__":
    main()
