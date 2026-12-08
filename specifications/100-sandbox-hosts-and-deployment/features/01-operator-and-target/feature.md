# Install the operator and select a target

**Status:** Approved for implementation. Acceptance is pending.

## Contract

Use `ewe_sandbox` as the operator name. The download script installs the released executable.
The `install` command detects the local platform and prepares its supported tools.
`--host` selects the control plane. `--driver` selects a runtime on that host.
A host supplies its default driver when the caller omits the driver.

Install the latest release with the published shell installer. The proposed guide has two steps:

```bash
curl -fsSL "$INSTALLER_URL" | bash -s -- --download-only
ewe_sandbox install
```

The release guide must supply a working installer address. An explicitly requested release tag overrides the default.
Reserve `local` for the machine running the client. A registry entry cannot override it. Use `--host local` for this machine. Use `--driver docker` to select Docker on the chosen host.

## Acceptance

```gherkin
Scenario: Install once and create remotely
  Given a Mac with the released operator and a registered Dark Tower host
  When the operator runs ewe_sandbox create --host darktower --name build
  Then Dark Tower starts the sandbox using its configured default driver
  And the client records the host and sandbox identifier

Scenario: Choose Docker on a named host
  When the operator creates a sandbox with --host darktower --driver docker
  Then the Docker driver runs on Dark Tower
```

[Specification](../../requirements.md)
