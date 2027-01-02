#!/usr/bin/env python3
"""Build the generated local browser fixture and run its live overlap test."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib


def copy_scaffold(explorer, fixture):
    for folder in ("application", "web"):
        shutil.copytree(
            explorer / folder,
            fixture / folder,
            ignore=shutil.ignore_patterns("target", "dist", "node_modules"),
            symlinks=True,
        )
        manifest = fixture / folder / "Cargo.toml"

        def dependency(match):
            package = (explorer / folder / match[1]).resolve()
            if package == explorer / "application":
                return match[0]
            return f'path = "{package.as_posix()}"'

        source = re.sub(r'path = "([^"]+)"', dependency, manifest.read_text())
        manifest.write_text(source)
    shutil.copy2(explorer / "ewe-ui.toml", fixture / "ewe-ui.toml")


def install_probe(repo, fixture):
    manifest = fixture / "web/Cargo.toml"
    source = manifest.read_text()
    before = '"dep:wasm-bindgen"]'
    extra = '"dep:wasm-bindgen", "dep:js-sys", "dep:foundation_ui_runtime", "dep:foundation_ui_wire"]'
    if source.count(before) != 1:
        raise RuntimeError("The generated web feature changed")
    source = source.replace(before, extra)
    workspace = tomllib.loads((repo / "Cargo.toml").read_text())["workspace"]["dependencies"]
    dependencies = "".join(
        f'{name} = {{ path = "{(repo / workspace[name]["path"]).as_posix()}", optional = true }}\n'
        for name in ("foundation_ui_runtime", "foundation_ui_wire")
    )
    dependencies += f'js-sys = {{ version = "{workspace["js-sys"]}", optional = true }}\n\n'
    before = "[build-dependencies]"
    if source.count(before) != 1:
        raise RuntimeError("The generated web dependencies changed")
    manifest.write_text(source.replace(before, dependencies + before))
    shutil.copy2(Path(__file__).with_name("local_overlap_app.rs"), fixture / "web/src/lib.rs")

    bootstrap = fixture / "web/client/app.js"
    source = bootstrap.read_text()
    before = '    view: "explorer",\n'
    if source.count(before) != 1:
        raise RuntimeError("The generated browser application view changed")
    bootstrap.write_text(
        source.replace(before, before + '    viewDataAction: "host:overlap_background_refresh",\n')
    )


def windows_build_env(base_env):
    """Return the build environment and optional temporary Cargo target on Windows."""
    build_env = dict(base_env)
    if os.name != "nt":
        return build_env, None
    # Use a short Cargo target path on Windows so compiler paths stay under 260 characters.
    existing = build_env.get("CARGO_TARGET_DIR", "")
    if existing and Path(existing).is_absolute() and len(existing) <= 64:
        return build_env, None
    candidates = [
        path
        for path in (build_env.get("RUNNER_TEMP"), tempfile.gettempdir())
        if path and os.path.isdir(path)
    ]
    temp_root = min(candidates, key=len) if candidates else None
    temp_target = Path(tempfile.mkdtemp(prefix="ewe-t-", dir=temp_root))
    build_env["CARGO_TARGET_DIR"] = str(temp_target)
    return build_env, temp_target


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="Use cached build dependencies")
    parser.add_argument("--prepare-only", action="store_true", help="Build without launching Chromium")
    parser.add_argument("--prepare-all", action="store_true", help="Build Explorer and the fixture without tests")
    args = parser.parse_args()

    explorer = Path(__file__).resolve().parents[3]
    repo = explorer.parents[3]
    ewe_ui = os.environ.get("EWE_UI_BIN") or shutil.which("ewe_ui")
    if not ewe_ui:
        raise RuntimeError("Set EWE_UI_BIN to the standard project builder")

    if sys.platform == "darwin":
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--format-version", "1"],
            cwd=repo,
            text=True,
        )
        target = Path(json.loads(metadata)["target_directory"])
        if not target.is_dir():
            raise RuntimeError("Set up the shared Cargo target before running this check")

    artifacts = repo / ".artefacts/foundation-ui-platforms/language"
    artifacts.mkdir(parents=True, exist_ok=True)
    fixture = Path(tempfile.mkdtemp(prefix="browser-local-overlap-", dir=artifacts))
    copy_scaffold(explorer, fixture)
    install_probe(repo, fixture)

    offline = ["--offline"] if args.offline else []
    links = []
    build_env, temp_target = windows_build_env(os.environ)
    try:
        if sys.platform == "darwin":
            for root in ([explorer, fixture] if args.prepare_all else [fixture]):
                for folder in ("application", "web"):
                    link = root / folder / "target"
                    if link.resolve() == target.resolve():
                        continue
                    link.symlink_to(target, target_is_directory=True)
                    links.append(link)
        if args.prepare_all:
            subprocess.run(
                [ewe_ui, "build", "--target", "web", *offline],
                cwd=explorer,
                env=build_env,
                check=True,
            )
        subprocess.run(
            ["cargo", "metadata", *offline, "--format-version", "1"],
            cwd=fixture / "web",
            env=build_env,
            stdout=subprocess.DEVNULL,
            check=True,
        )
        subprocess.run(
            [ewe_ui, "build", "--target", "web", *offline],
            cwd=fixture,
            env=build_env,
            check=True,
        )
    finally:
        for link in links:
            if link.is_symlink():
                link.unlink()
        if temp_target is not None:
            shutil.rmtree(temp_target, ignore_errors=True)

    dist = fixture / "web/dist"
    (artifacts / "browser-local-overlap.txt").write_text(str(dist), encoding="utf-8")
    print(f"Local browser overlap fixture: {dist}", flush=True)
    if not (args.prepare_only or args.prepare_all):
        env = os.environ | {"EWE_OVERLAP_BROWSER_DIST": str(dist)}
        subprocess.run(
            [
                "cargo", "test", "--locked", *offline, "-p", "component_explorer",
                "--features", "overlap-acceptance", "--test", "acceptance",
                "local_overlap::", "--", "--test-threads=1",
            ],
            cwd=repo,
            env=env,
            check=True,
        )


if __name__ == "__main__":
    main()
