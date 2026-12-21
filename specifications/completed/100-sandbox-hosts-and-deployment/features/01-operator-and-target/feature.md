# Install the operator and select a target

**Status:** Current scope closes on 21 December 2026. Native driver selection and remote guest checks pass. The owner transfers current public Windows installation and physical client verification to the [external verification workbench](../../../../../.workbenches/sandbox-external-verification/WORKBENCH.md). [Current acceptance record](../../progress.md#current-scope-closure-on-21-december-2026).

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

## Default storage and guest discovery

The owner selects `$HOME/config/ewe_sandbox` as the default sandbox directory.
The installer and operator use the same path resolver.
Keep the registry, credentials, durable state, and downloaded tools under that directory by default.
Keep explicit directory and guest executable overrides available.
Preserve access to existing host registrations and credentials during upgrade.
The runtime selects the installed guest for the required architecture.

Given a clean home directory and an installed operator,
when the user installs the runtime and starts a Docker sandbox,
then the runtime locates its guest without shell exports or architecture commands.

Given a saved host from an earlier installation,
when an operator upgrades and selects that host,
then the client uses the existing identity and credential.

Given an explicit path override,
when the operator installs or runs a sandbox,
then it uses the configured path for that resource.

[Driver selection and release images](drivers-and-release-images.md)
