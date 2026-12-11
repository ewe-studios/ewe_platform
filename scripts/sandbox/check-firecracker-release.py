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

vendor_path = "infrastructure/firecracker"
entry = subprocess.check_output(
    ["git", "-C", repo, "ls-files", "--stage", "--", vendor_path], text=True
).strip()
if entry != f"160000 {commit} 0\t{vendor_path}":
    raise SystemExit(f"The Firecracker submodule does not select {commit}")

with (specs / "firecracker.yaml").open("rb") as swagger:
    digest = hashlib.file_digest(swagger, "sha256").hexdigest()
if digest != pin["firecracker_swagger_sha256"]:
    raise SystemExit("The Firecracker Swagger file does not match the release manifest")

download = (
    "https://raw.githubusercontent.com/firecracker-microvm/firecracker/"
    f"{commit}/src/firecracker/swagger/firecracker.yaml"
)
with subprocess.Popen(
    ["curl", "--fail", "--silent", "--show-error", "--location", "--retry", "2", download],
    stdout=subprocess.PIPE,
) as fetch:
    assert fetch.stdout is not None
    upstream_digest = hashlib.file_digest(fetch.stdout, "sha256").hexdigest()
    if fetch.wait() != 0:
        raise SystemExit("Cannot fetch the pinned Firecracker Swagger file")
if upstream_digest != digest:
    raise SystemExit(f"The Firecracker Swagger file differs from upstream {commit}")

openapi = repo / "artefacts/cloud_providers/firecracker/openapi.json"
with openapi.open("rb") as source:
    openapi_digest = hashlib.file_digest(source, "sha256").hexdigest()
if openapi_digest != pin["firecracker_openapi_sha256"]:
    raise SystemExit("The converted Firecracker API differs from the release manifest")
with openapi.open() as source:
    if json.load(source)["info"]["version"] != version:
        raise SystemExit("The converted Firecracker API does not match the runtime version")
