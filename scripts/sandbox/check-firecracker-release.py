#!/usr/bin/env python3
"""Check the vendored Firecracker API against the runtime release."""

import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

repo = Path(__file__).resolve().parents[2]
specs = repo / "backends/foundation_sandbox/specs"
pin = tomllib.loads((specs / "firecracker-release.toml").read_text())
upstream = "https://github.com/firecracker-microvm/firecracker"
commit = pin["firecracker_commit"]
version = pin["firecracker_version"]
tag = f"refs/tags/v{version}^{{}}"
resolved = subprocess.check_output(
    ["git", "ls-remote", upstream, tag], text=True
).strip()
if resolved != f"{commit}\t{tag}":
    raise SystemExit(f"Firecracker v{version} does not point to {commit}")

with (specs / "firecracker.yaml").open("rb") as swagger:
    digest = hashlib.file_digest(swagger, "sha256").hexdigest()
if digest != pin["firecracker_swagger_sha256"]:
    raise SystemExit("The Firecracker Swagger file does not match the release manifest")

download = (
    "https://raw.githubusercontent.com/firecracker-microvm/firecracker/"
    f"{commit}/src/firecracker/swagger/firecracker.yaml"
)
upstream_sha = subprocess.run(
    ["curl", "--fail", "--silent", "--show-error", "--location", "--retry", "2", download],
    stdout=subprocess.PIPE,
    check=True,
)
if hashlib.sha256(upstream_sha.stdout).hexdigest() != digest:
    raise SystemExit(f"The Firecracker Swagger file differs from upstream {commit}")

with (repo / "artefacts/cloud_providers/firecracker/openapi.json").open() as source:
    if json.load(source)["info"]["version"] != version:
        raise SystemExit("The converted Firecracker API does not match the runtime version")
