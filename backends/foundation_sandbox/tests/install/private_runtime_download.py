"""Verify the ordinary private firmware install using a signed local release.

Build the operator with the images and testing features and static libkrun.
Use ../../docs/guides/release/how-to-install-private-libkrun.md for host prerequisites,
commands, expected results, and cleanup.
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

    def archive(
        self, tag, abi, invalid_signature=False, mode="static", library=None, dependencies=()
    ):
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
        descriptor = f'mode = "{mode}"\nfirmware_abi = {abi}\n'
        members = [placeholder, libraries / self.firmware.name, metadata]
        if library is not None:
            shutil.copyfile(library, libraries / library.name)
            members.append(libraries / library.name)
        if dependencies:
            dependency_names = []
            for dependency in dependencies:
                shutil.copyfile(dependency, libraries / dependency.name)
                members.append(libraries / dependency.name)
                dependency_names.append(f'"lib/ewe-sandbox/{dependency.name}"')
            descriptor += f'dependencies = [{", ".join(dependency_names)}]\n'
        metadata.write_text(descriptor)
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


def shared_library_fixture(root):
    support_source = root / "support.c"
    libkrun_source = root / "libkrun.c"
    support_source.write_text("int private_value(void) { return 9; }\n")
    libkrun_source.write_text("""
extern int private_value(void);
int krun_set_log_level(unsigned int value) { return (int)value; }
int krun_create_ctx(void) { return 1; }
int krun_set_vm_config(unsigned int context, unsigned char cpus, unsigned int memory) { return (int)(context + cpus + memory); }
int krun_add_virtiofs3(unsigned int context, const char *tag, const char *path, unsigned long long shm, _Bool read_only) { return (int)(context + shm + read_only + (tag != 0) + (path != 0)); }
int krun_fs_add_overlay_file(unsigned int context, const char *tag, const char *path, const unsigned char *data, unsigned long length, unsigned int mode, _Bool one_shot) { return (int)(context + length + mode + one_shot + (tag != 0) + (path != 0) + (data != 0)); }
int krun_disable_implicit_vsock(unsigned int context) { return (int)context; }
int krun_add_vsock(unsigned int context, unsigned int flags) { return (int)(context + flags); }
int krun_add_vsock_port2(unsigned int context, unsigned int port, const char *path, _Bool listen) { return (int)(context + port + listen + (path != 0)); }
int krun_set_port_map(unsigned int context, const char *const *ports) { return (int)(context + (ports != 0)); }
int krun_set_exec(unsigned int context, const char *path, const char *const *args, const char *const *env) { return (int)(context + (path != 0) + (args != 0) + (env != 0)); }
int krun_start_enter(unsigned int context) { return (int)context; }
int krun_get_max_vcpus(void) { return private_value(); }
int krun_has_feature(unsigned long long feature) { return (int)feature; }
int krun_set_kernel(unsigned int context, const char *path, unsigned int format, const char *command_line, const char *initramfs) { return (int)(context + format + (path != 0) + (command_line != 0) + (initramfs != 0)); }
""")

    if platform.system() == "Darwin":
        dependency = root / "libprivate-test-dependency.dylib"
        library = root / "libkrun.1.dylib"
        dependency_flags = ["-dynamiclib", "-Wl,-install_name,libprivate-test-dependency.dylib"]
        library_flags = ["-dynamiclib", "-Wl,-install_name,libkrun.1.dylib"]
    else:
        dependency = root / "libprivate-test-dependency.so"
        library = root / "libkrun.so.1"
        dependency_flags = ["-shared", "-fPIC", "-Wl,-soname,libprivate-test-dependency.so"]
        library_flags = ["-shared", "-fPIC", "-Wl,-soname,libkrun.so.1"]

    subprocess.run(
        ["cc", *dependency_flags, "-o", dependency, support_source],
        check=True,
        capture_output=True,
    )
    subprocess.run(
        ["cc", *library_flags, "-o", library, libkrun_source, "-L", root, "-lprivate-test-dependency"],
        check=True,
        capture_output=True,
    )
    return library, dependency


def exercise(operator, firmware, openssl, temporary, guest_assets, guest_tag):
    arch = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[platform.machine()]
    suffix = {"Linux": "unknown-linux-gnu", "Darwin": "apple-darwin"}[platform.system()]
    root = Path(temporary)
    fixture = ReleaseFixture(root, f"{arch}-{suffix}", firmware, openssl)
    initial = fixture.archive("agent_sandbox-v91.0.0", 5)
    update = fixture.archive("agent_sandbox-v91.1.0", 5)
    incompatible = fixture.archive("agent_sandbox-v91.2.0", 999)
    invalid = fixture.archive("agent_sandbox-v91.3.0", 5, invalid_signature=True)
    shared_library, shared_dependency = shared_library_fixture(root)
    shared = fixture.archive(
        "agent_sandbox-v91.4.0",
        5,
        mode="shared",
        library=shared_library,
        dependencies=[shared_dependency],
    )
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

            fixture.online = True
            fixture.visible = [shared]
            run("install")
            shared_install = installed()
            assert shared_install[1] == shared["tag_name"]
            shared_runtime = shared_install[0] / "runtime/lib/ewe-sandbox"
            private_library = shared_runtime / shared_library.name
            private_dependency = shared_runtime / shared_dependency.name
            assert private_library.is_file() and private_dependency.is_file()
            report = run("doctor", "--driver", "libkrun")
            assert str(private_library) in report and "at most 9 vCPUs" in report

            private_dependency.unlink()
            failure = run("doctor", "--driver", "libkrun", success=False)
            assert str(private_dependency) in failure
            fixture.online = False
            repair_requests = len(fixture.requests)
            run("install", "--driver", "libkrun")
            shared_repaired = installed()
            assert shared_repaired[1] == shared["tag_name"]
            assert shared_repaired[0] != shared_install[0]
            repaired_dependency = shared_repaired[0] / "runtime/lib/ewe-sandbox" / shared_dependency.name
            assert repaired_dependency.is_file()
            assert not any(path.startswith("/download/") for path in fixture.requests[repair_requests:])
            report = run("doctor", "--driver", "libkrun")
            assert str(repaired_dependency.parent / shared_library.name) in report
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
