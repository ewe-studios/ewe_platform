#!/usr/bin/env python3
"""Check the feature map against the crate manifest and runner configuration."""
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[4]
with (root / "backends/foundation_core/Cargo.toml").open("rb") as handle:
    manifest = tomllib.load(handle)
with (root / "ci/packages.toml").open("rb") as handle:
    policy = tomllib.load(handle)

features = dict(manifest["features"])
# Cargo creates an implicit feature for an optional dependency unless dep: hides it.
hidden = {edge[4:] for edges in features.values() for edge in edges if edge.startswith("dep:")}
dependency_tables = [manifest.get("dependencies", {})]
dependency_tables.extend(target.get("dependencies", {}) for target in manifest.get("target", {}).values())
for dependencies in dependency_tables:
    for name, settings in dependencies.items():
        if isinstance(settings, dict) and settings.get("optional") and name not in hidden:
            features.setdefault(name, [f"dep:{name}"])

package = policy["packages"]["foundation_core"]
defaults = policy["defaults"]
separate = package["separate-features"]
assert all(name in features for name in separate), "Unknown separate feature"


def blocked_features(names):
    """Follow reverse feature edges, as foundation_ci does."""
    blocked = set(names)
    while True:
        expanded = blocked | {
            name for name, edges in features.items()
            if any(edge.split("/")[0] in blocked for edge in edges)
        }
        if expanded == blocked:
            return blocked
        blocked = expanded


def native_runs(reserved):
    unavailable = blocked_features(reserved)
    grouped = sorted(set(features) - blocked_features(separate) - unavailable)
    return [",".join(grouped)] + [name for name in separate if name not in unavailable]


lines = [
    "| Feature | Enables |",
    "| --- | --- |",
]
for name, edges in sorted(features.items()):
    lines.append(f"| `{name}` | " + (", ".join(f"`{edge}`" for edge in edges) or "None") + " |")
lines.extend(["", "| Platform | Feature sets with default features disabled |", "| --- | --- |"])
for platform, reserved in [("Linux", []), ("macOS", defaults["linux-only-features"])]:
    key = platform.lower()
    assert not package.get(f"{key}-runs"), f"Explicit {platform} profiles need review"
    lines.append(f"| {platform} | " + ", ".join(f"`{run}`" for run in native_runs(reserved)) + " |")
assert package.get("windows-tests") == "none", "Review Windows native runs"
lines.append(f"| Windows | {package['windows-reason']} |")
lines += ["", "WebAssembly compiler checks:", ""]
lines.extend(f"- `{run}`" for run in package["wasm-runs"])
error = package["wasm-expect-error"]
lines.append(f"- `{error['run']}` must fail with ``{error['contains']}``.")
snapshot = "\n".join(lines)
record = Path(__file__).with_name("feature-map.md").read_text()
if snapshot not in record:
    print(snapshot)
    raise SystemExit("Feature map drift: compare the inventory with feature-map.md")
print("PASS: foundation_core feature map matches the manifest and package policy.")
