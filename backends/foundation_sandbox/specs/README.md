# Vendored Firecracker API

The release manifest in [firecracker-release.toml](firecracker-release.toml)
pins the release, source commit, Swagger file and executable digests.
The installer, generator, runtime workflow and source submodule use one commit.

The Swagger 2 file is `firecracker.yaml`. Copy it from
`src/firecracker/swagger/firecracker.yaml` at the commit in the manifest.
The continuous integration (CI) check verifies the tag commit, Swagger
digest, OpenAPI digest, OpenAPI version and tracked submodule revision.

From the repository root, convert the file and regenerate the driver:

```bash
python3 scripts/openapi/swagger2openapi.py \
  --src backends/foundation_sandbox/specs/firecracker.yaml \
  --out artefacts/cloud_providers/firecracker/openapi.json
cargo check --locked -p foundation_sandbox --features firecracker
```

To update Firecracker, select a stable upstream tag. Verify its commit and
published executable digests for both architectures. Update the submodule,
manifest and Swagger file together. Run the converter and generator again.
Run the sandbox workflow against the pinned executable.
