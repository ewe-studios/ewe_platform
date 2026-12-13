"""Build an installed CLI's browser starter online and offline, then exercise its Rust counter."""
import argparse
import base64
import functools
import hashlib
import http.server
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import threading

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("chromium", type=Path)
parser.add_argument("--archive", type=Path, help="Serve an unreleased runtime archive on loopback")
parser.add_argument("--workspace", type=Path, help="Use local Rust crates for an unreleased version")
options = parser.parse_args()
binary = options.binary.resolve()
chrome = options.chromium.resolve()


class ScriptRequests(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path.endswith(".js"):
            self.server.scripts.append(self.path)
        super().do_GET()


def serve(directory):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(
        ScriptRequests, directory=directory
    ))
    server.scripts = []
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def counter(project, script, inspection):
    original = (project / "index.html").read_bytes()
    button = b'''<script>
      const timer = setInterval(() => {
        const button = document.querySelector('button');
        if (button.disabled) return;
        clearInterval(timer);
        button.click();
        const present = typeof globalThis.FoundationUiInspection?.BrowserFacts === 'function';
        document.body.dataset.inspection = present ? 'present' : 'absent';
      }, 25);
    </script>'''
    (project / "test.html").write_bytes(original + button)
    server = serve(project)
    try:
        with tempfile.TemporaryDirectory() as profile:
            result = subprocess.run([chrome, "--headless", "--disable-gpu", "--disable-background-networking",
                                     "--user-data-dir=" + profile, "--virtual-time-budget=5000", "--dump-dom",
                                     f"http://127.0.0.1:{server.server_port}/test.html"],
                                    check=True, capture_output=True, text=True, timeout=60)
            assert "<output>1</output>" in result.stdout, result.stdout
            assert f'data-inspection="{inspection}"' in result.stdout, result.stdout
            assert server.scripts == [f"/{script}"], server.scripts
    finally:
        server.shutdown()
        server.server_close()
        (project / "test.html").unlink()


def lock_runtime_archive(web, archive, registry):
    with tarfile.open(archive) as package:
        with package.extractfile("package/package.json") as manifest:
            published = json.load(manifest)
    name = "@ewe-studios/foundation-wasm-ui"
    assert published["name"] == name
    version = published["version"]
    with archive.open("rb") as payload:
        digest = hashlib.file_digest(payload, "sha512").digest()
    integrity = "sha512-" + base64.b64encode(digest).decode("ascii")

    # Only the archive check opts into the external runtime.
    with (web / "browser.toml").open("a") as settings:
        settings.write('\nnpm_lock = "package-lock.json"\n')
    dependencies = {name: version}
    (web / "package.json").write_text(json.dumps({"private": True, "dependencies": dependencies}))
    packages = {
        "": {"dependencies": dependencies},
        f"node_modules/{name}": {
            "version": version,
            "resolved": f"http://127.0.0.1:{registry.server_port}/{archive.name}",
            "integrity": integrity,
        },
    }
    lock = {"lockfileVersion": 3, "requires": True, "packages": packages}
    (web / "package-lock.json").write_text(json.dumps(lock))


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    subprocess.run([binary, "new", "--name", "FieldNotes", "--target", "web"], cwd=root, check=True)
    project = root / "FieldNotes"
    web = project / "web"
    if options.workspace:
        meta = subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
                                       cwd=options.workspace)
        sources = {p["name"]: Path(p["manifest_path"]).parent for p in json.loads(meta)["packages"]
                   if p["name"].startswith("foundation_")}
        with (web / "Cargo.toml").open("a") as manifest:
            manifest.write("\n[patch.crates-io]\n")
            for name, source in sorted(sources.items()):
                manifest.write(name + " = { path = " + json.dumps(str(source)) + " }\n")
    registry = None
    if options.archive:
        archive = options.archive.resolve(strict=True)
        registry = serve(archive.parent)
        lock_runtime_archive(web, archive, registry)
    env = dict(os.environ, npm_config_cache=str(root / "npm-cache"))
    if registry:
        # The archive comes from this registry. Keep npm URL restrictions active.
        env["npm_config_registry"] = f"http://127.0.0.1:{registry.server_port}/"
    env.pop("CARGO_NET_OFFLINE", None)
    env.pop("EWE_UI_OFFLINE", None)
    cmd = [binary, "build", "--target", "web"]
    try:
        subprocess.run(cmd, cwd=project, env=env, check=True)
    finally:
        if registry:
            registry.shutdown()
            registry.server_close()
    assets = web / "dist"
    names = ["bundle.js", "bundle.tools.js", "module.wasm", "index.html", "app/title.txt"]
    expected = {name: (assets / name).read_bytes() for name in names}
    user_file = assets / "user-note.txt"
    user_file.write_text("Keep this file across publications.")
    for name in expected:
        (assets / name).unlink()
    (web / ("package-lock.json" if options.archive else "browser.toml")).touch()
    subprocess.run(cmd + ["--offline"], cwd=project, env=env, check=True)
    assert expected == {name: (assets / name).read_bytes() for name in expected}
    assert user_file.read_text() == "Keep this file across publications."
    counter(assets, "bundle.tools.js", "present")
    print("Both development builds produced identical files. Chromium ran the counter with tools.")

    subprocess.run(cmd + ["--release", "--offline"], cwd=project, env=env, check=True)
    assert all((assets / name).is_file() for name in names)
    assert user_file.read_text() == "Keep this file across publications."
    counter(assets, "bundle.js", "absent")
    print("Chromium ran the release counter without requesting tools.")
