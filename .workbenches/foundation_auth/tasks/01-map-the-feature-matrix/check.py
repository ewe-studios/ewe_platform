#!/usr/bin/env python3
"""Verify feature-map.md against foundation_auth Cargo.toml and ci/packages.toml."""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path


def parse_wasm_run_features(entry: str) -> list[str]:
    """Extract feature names from a Cargo CLI flag string."""
    match = re.search(r"--features\s+([^\s]+)", entry)
    if not match:
        return []
    return [item.strip() for item in match.group(1).split(",") if item.strip()]


def main() -> int:
    root = Path(__file__).resolve().parents[4]
    manifest_path = root / "backends" / "foundation_auth" / "Cargo.toml"
    policy_path = root / "ci" / "packages.toml"
    map_path = Path(__file__).with_name("feature-map.md")

    with manifest_path.open("rb") as handle:
        manifest = tomllib.load(handle)
    with policy_path.open("rb") as handle:
        policy = tomllib.load(handle)
    map_text = map_path.read_text(encoding="utf-8")

    features = dict(manifest.get("features", {}))
    # Cargo creates an implicit feature for an optional dependency unless dep: hides it.
    hidden = {
        edge[4:]
        for edges in features.values()
        for edge in edges
        if edge.startswith("dep:")
    }
    dep_tables = [manifest.get("dependencies", {})]
    dep_tables.extend(
        target.get("dependencies", {})
        for target in manifest.get("target", {}).values()
    )
    for dependencies in dep_tables:
        for name, settings in dependencies.items():
            if isinstance(settings, dict) and settings.get("optional") and name not in hidden:
                features.setdefault(name, [f"dep:{name}"])

    errors: list[str] = []

    # Check every declared feature appears in feature-map.md.
    for name in sorted(features):
        marker = f"| `{name}` |"
        if marker not in map_text:
            errors.append(f"Missing feature row in feature-map.md: {name}")

    # Check ci/packages.toml wasm-runs entries against Cargo.toml and feature-map.md.
    package = policy["packages"]["foundation_auth"]
    wasm_runs = package.get("wasm-runs", [])
    if not wasm_runs:
        errors.append("Missing wasm-runs for foundation_auth in ci/packages.toml")

    for entry in wasm_runs:
        for feat in parse_wasm_run_features(entry):
            if feat not in features:
                errors.append(
                    f"wasm-runs entry '{entry}' references unknown feature '{feat}'"
                )
            elif f"`{feat}`" not in map_text:
                errors.append(
                    f"wasm-runs feature '{feat}' is absent from feature-map.md"
                )
        if f"`{entry}`" not in map_text:
            errors.append(f"Missing wasm-runs entry in feature-map.md: {entry}")

    # Verify Windows opt-out reference matches ci/packages.toml.
    if package.get("windows-tests") == "none" and "#531" not in map_text:
        errors.append("Missing Windows Issue #531 opt-out note in feature-map.md")

    if errors:
        for err in errors:
            print(f"DRIFT: {err}", file=sys.stderr)
        return 1

    print(
        f"PASS: verified {len(features)} features and {len(wasm_runs)} wasm-runs "
        f"for foundation_auth."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
