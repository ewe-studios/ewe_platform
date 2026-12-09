#!/usr/bin/env python3
"""Check the Cargo metadata that the desktop feature matrix uses."""

import json
from pathlib import Path
import subprocess
import sys
import tomllib


def check_matrix_source(repo):
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"],
        cwd=repo,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(result.stdout)
    members = set(metadata["workspace_members"])
    packages = {
        package["name"]: package
        for package in metadata["packages"]
        if package["id"] in members
    }
    manifests = {
        "ewe_ui": repo / "bin/ewe_ui/Cargo.toml",
        "foundation_ui_native": repo / "backends/foundation_ui_native/Cargo.toml",
    }

    for name, manifest_path in manifests.items():
        package = packages[name]
        if Path(package["manifest_path"]).resolve() != manifest_path:
            raise ValueError(f"{name}: Cargo reports a different workspace manifest")

        with manifest_path.open("rb") as manifest_file:
            manifest = tomllib.load(manifest_file)
        for feature, dependencies in manifest.get("features", {}).items():
            if sorted(package["features"][feature]) != sorted(dependencies):
                raise ValueError(f"{name}: Cargo reports a different {feature} feature")

        expected = {
            (target, dependency)
            for target, tables in manifest.get("target", {}).items()
            for dependency in tables.get("dependencies", {})
        }
        actual = {
            (dependency["target"], dependency["rename"] or dependency["name"])
            for dependency in package["dependencies"]
            if dependency["target"] and dependency["kind"] is None
        }
        if actual != expected:
            raise ValueError(f"{name}: Cargo reports different target dependencies")

    native = [
        dependency
        for dependency in packages["ewe_ui"]["dependencies"]
        if dependency["name"] == "foundation_ui_native"
        and dependency["kind"] is None
        and dependency["target"] is None
    ]
    if len(native) != 1 or "tasks" not in native[0]["features"]:
        raise ValueError("ewe_ui must request the native tasks feature")


if __name__ == "__main__":
    try:
        check_matrix_source(Path.cwd().resolve())
    except subprocess.CalledProcessError as error:
        print(error.stderr, file=sys.stderr, end="")
        sys.exit(error.returncode)
    except (OSError, ValueError, KeyError) as error:
        sys.exit(str(error))
    print("The desktop matrix sources match Cargo metadata.")
