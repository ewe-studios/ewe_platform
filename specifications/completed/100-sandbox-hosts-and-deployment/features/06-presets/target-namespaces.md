# Target-namespaced presets and Cloudflare activation

**Status:** Approved for implementation on 2026-12-12. The owner answered the open questions.
**Issues:** #1939, #1881 (state machine is separate).

## Glossary

| Term | Meaning |
| --- | --- |
| Preset | A saved set of deployment steps. |
| Target | The place that runs the deployment: Firecracker, libkrun, Docker, or Cloudflare. |
| Target namespace | One key in the release catalog. The key holds the presets for one target. |
| Release catalog | The versioned JSON file that lists release artifacts and presets. |
| Worker | A Cloudflare program that runs on demand. |
| Worker modules | The script and JSON files that form a Worker. A checksum protects them. |
| Container image | A packaged program and its files. A digest identifies it. |
| Cloudflare Worker preset | A preset with Worker modules and a compatible image. |
| Cloudflare container preset | A preset with a container image only. |
| Deployment authority | The permission and credentials that let the deployer use the project's Cloudflare account. |
| Secret store | A protected storage area for passwords and keys. |
| Checksum | A value computed from file bytes. |
| Cloudflare Access | A Cloudflare service that authenticates users before they reach a Worker. |

## Problem

The release catalog stores all presets in one flat list.
The native preset resolver reads the list and finds the Cloudflare entry.
It then stops with "the selected project has no configured preset startup path."
The native resolver has no Cloudflare start operation.
The guard hides the missing path.

Two targets share one resolver.
Cloudflare has two forms: Worker and container.
The catalog does not state the form in its key.

Cloudflare Access is mandatory for every Cloudflare deployment.
The owner wants Access to be optional.
The default must not require Access coordination.

## Files and measured cause

The flat catalog list is in `backends/foundation_sandbox_release/src/lib.rs`.
The preset resolver and guard are in `backends/foundation_sandbox/src/native/workload/preset.rs`.
The Cloudflare deployer is in `backends/foundation_sandbox/src/project_deploy/cloudflare.rs`.
The catalog generator is in `backends/foundation_ci/src/sandbox_release.rs`.
The catalog tests are in `backends/foundation_sandbox_release/tests/preset.rs` and `backends/foundation_ci/tests/release_tools.rs`.
The native startup is in `backends/foundation_sandbox/src/shared/preset_startup.rs`.
The mandatory Access text is in `specifications/completed/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md` and `requirements.md`.

The measured cause is two facts:

- The catalog stores one `Vec<PresetEntry>`. The resolver scans it and stops at the Cloudflare entry. The stop is in `preset.rs`.
- The plan text requires Access for every personal Worker deployment.

The tests that must fail on the old code:

- A test resolves a Cloudflare preset from the `cloudflareworker` map. The old flat list has no key, so the test fails.
- A default Cloudflare deployment test asserts zero Access management requests. The old mandatory path makes Access requests, so the test fails.

## Goals

- Group the catalog by target.
- Resolve only the selected target.
- Keep the native and Cloudflare paths separate.
- Support both Cloudflare forms.
- Make Cloudflare Access opt-in with `--with-cf-access`.
- Keep the versioned base, architecture, and checksum checks.

## Non-goals

- Change the agent service manifest.
- Send guest files or kernel files to Cloudflare.
- Replace the project deployer.
- Change the deployment state machine. Issue #1881 owns that.
- Remove the existing Cloudflare Access code. The code stays, gated by the flag.

## Design

### Target enum

Add a target enum with five values:

| Value | JSON name |
| --- | --- |
| `Firecracker` | `firecracker` |
| `Libkrun` | `libkrun` |
| `Docker` | `docker` |
| `CloudflareWorker` | `cloudflareworker` |
| `CloudflareContainer` | `cloudflarecontainer` |

`PresetTarget` is a distinct enum. Do not alias `PresetPlatform`.
The current `PresetPlatform` lacks `Libkrun`.
The current `KernelDriver` already knows `Libkrun`.

### Catalog map

`Catalog.presets` is a map, not a list.
Each map value is a list.

```rust
pub presets: BTreeMap<PresetTarget, Vec<PresetEntry>>
```

`BTreeMap` gives stable JSON order.
Lookup is the same as a hashmap.

```json
"presets": {
  "firecracker":         [ ... ],
  "libkrun":             [ ... ],
  "docker":              [ ... ],
  "cloudflareworker":    [ ... ],
  "cloudflarecontainer": [ ... ]
}
```

Each Cloudflare form has its own key.
One base name can exist as a Worker and as a container.

### Artifact variants

| Variant | Fields | Target |
| --- | --- | --- |
| `Firecracker` | disk, kernel | `firecracker` |
| `Libkrun` | disk, kernel | `libkrun` |
| `Docker` | image | `docker` |
| `CloudflareWorker` | modules, image | `cloudflareworker` |
| `CloudflareContainer` | image | `cloudflarecontainer` |

The variant selects the deployment form.
The list key selects the deployment path.

### Selection

1. The host probe or the Sandboxfile selects the target.
2. The resolver reads `presets.get(target)`.
3. It matches the base and architecture in that list only.
4. It rejects a missing entry, a duplicate, or a target mismatch.
5. It verifies the artifact checksum.

The resolver never reads another target's list.

### Native path

The native path handles `firecracker`, `libkrun`, and `docker`.
It builds the native startup from the guest manifest.
It does not read the Cloudflare lists.
The guard is removed. The target dispatch happens before the resolver.
`deploy --preset` selects a libkrun preset on a libkrun host.
A libkrun-only install stages the libkrun preset images.
The Firecracker driver condition must not gate libkrun staging.

### Cloudflare path

The Cloudflare path handles `cloudflareworker` and `cloudflarecontainer`.
It reads the list for the selected form.
A container preset does not need a `program` recipe.
The container image carries the program.
The registered project's deployment authority applies the preset.
`CloudflareWorker` uses the Worker modules and the compatible image.
`CloudflareContainer` uses the container image.
Both use the registered project's deployment authority.
Model credentials stay in the deployment's secret store.
The existing Cloudflare project deployer applies the plan and verifies the result.
The native workload archive is not used.

The Cloudflare container image must be Linux x86-64.
Reject an Arm64 image in both Cloudflare variants.

### Cloudflare Access is opt-in

The default Cloudflare deployment does not use Cloudflare Access.
Creating a personal control plane requires `--email` in token and Access modes.
Its identity is `(Cloudflare account identifier, normalized owner email, control-plane name)`.
The identity uses a versioned, length-prefixed encoding in that order. Registration reads the existing plane's owner binding.

- Add `--with-cf-access` to Cloudflare deployment and registration.
- Without the flag, the deployment makes zero Access management requests.
- Without the flag, the control-plane token controls access.
- Without the flag, the client does not coordinate who is allowed.

With `--with-cf-access`:

- The deployer creates or updates the Access application and policy.
- Access creation verifies that the normalized owner email matches the authenticated subject.
- The versioned, length-prefixed identity is `(Cloudflare account identifier, normalized owner email, control-plane name)`, in that order.
- Registration reads the existing plane's authenticated owner binding. Later commands use the saved host alias without asking for owner email again.
- The owner can selectively allow users.
- The existing Access code and tests apply.

The existing Access code stays in the tree.
It runs only when the flag is on.

The live test has two forms:

- Default: no Access session. The test uses the account deployment token.
- Access on: the owner signs in. The test verifies selective email access.

### Catalog version

Bump the catalog version.
The generator groups entries by target.
Versions 4 and 5 are rejected. The reader accepts version 6.
An installed client needs a version 6 catalog after the upgrade.
Version 6 always requires the agent preset. A program-only catalog is invalid.
Version 6 also requires libkrun presets for both architectures.
The release produces the complete set for every target and architecture.
The `sandbox-worker-archive` task packages `agent-rpc-worker.tar.gz` and its checksum.
The `sandbox-preset-manifest` task adds the release kernels, the Docker rows, and the Worker row.
The preset producer run supplies the Firecracker and libkrun agent disks.
The release rejects an empty or digest-free image reference.
The `sandbox_preset_run` selector in `.github/workflows/release.yaml` selects that producer.

## Diagrams

```mermaid
flowchart LR
  A[Host probe or Sandboxfile] --> B[Select target]
  B --> C[Catalog map]
  C --> D[Native list]
  C --> E[Cloudflare list]
  D --> F[Native workload path]
  E --> G[Cloudflare project deployer]
  G --> H[Worker modules and image]
  G --> I[Container image]
```

_Caption: The target selects one catalog list. The list selects one deployment path._

```mermaid
sequenceDiagram
  participant C as Client
  participant R as Catalog resolver
  participant D as Cloudflare deployer
  participant A as Cloudflare Access
  participant P as Cloudflare account
  C->>R: Select target and preset
  R->>R: Read cloudflare list and verify artifact
  R->>D: Pass Worker modules or container image
  alt --with-cf-access
    D->>A: Create or update the Access policy
  end
  D->>P: Apply the deployment plan
  P-->>D: Return the deployment result
  D-->>C: Return Ready or Failed
```

_Caption: Access runs only when the flag is on. The deployer uses the project authority in both cases._

## Acceptance

```gherkin
Scenario: Resolve each target from its own list
  Given a catalog with firecracker, libkrun, docker, cloudflareworker, and cloudflarecontainer lists
  When the client selects a preset for one target
  Then the resolver reads only that target's list
  And the selected artifact matches the target key

Scenario: Reject a target mismatch
  Given a preset listed under firecracker
  When the client selects it for cloudflare
  Then the resolver rejects it before upload

Scenario: Resolve a Cloudflare Worker preset
  Given a cloudflareworker entry with Worker modules and an image
  When the client selects it
  Then the deployer receives the modules and the image
  And the native workload archive is not used

Scenario: Resolve a Cloudflare container preset
  Given a cloudflarecontainer entry with a container image
  When the client selects it
  Then the deployer receives the image
  And the native workload archive is not used

Scenario: One base name in both Cloudflare forms
  Given a cloudflareworker entry and a cloudflarecontainer entry with the same base
  When the client resolves each form
  Then each form resolves without ambiguity

Scenario: Resolve a libkrun preset and stage its images
  Given a libkrun-only installation and a libkrun preset
  When the client deploys the preset
  Then the resolver selects the libkrun list
  And the install stages the libkrun preset images

Scenario: Reject an old flat catalog
  Given a version 4 or version 5 catalog
  When the client reads it
  Then it reports an unsupported version

Scenario: Reject a catalog without the agent preset
  Given a version 6 catalog with program presets only
  When the validator checks it
  Then it reports an invalid preset

Scenario: Default Cloudflare deployment uses no Access
  Given a Cloudflare preset and no --with-cf-access flag
  When the deployer applies the plan
  Then it makes zero Access management requests
  And the control-plane token controls access

Scenario: Access is opt-in
  Given a Cloudflare preset and --with-cf-access
  When the owner deploys it
  Then the deployer creates or updates the Access policy
  And the deployment binds the owner email
  And the owner can allow another email

Scenario: Live preset on a hosted Worker
  Given a registered Cloudflare project and a real model
  When the owner deploys a named preset
  Then the Worker streams a reply
  And a replacement keeps the deployment valid
  And removal deletes the resources
```

## Verify

Set `CARGO_TARGET_DIR` to a worker-owned directory under `/Volumes/MacMaster/cargo-targets`.
Keep `CARGO_HOME` shared at its default.
Run Linux checks on Dark Tower.

```text
cargo test -p foundation_sandbox_release --test integration preset
cargo test -p foundation_ci --test integration release_tools
cargo test -p foundation_sandbox --test mod --features deploy-cloudflare-cli,testing preset
cargo clippy -p foundation_sandbox_release -p foundation_ci --all-targets --no-deps -- -D warnings
cargo clippy -p foundation_sandbox --lib --features deploy-cloudflare-cli,installer-runtime,images,testing --no-deps -- -D warnings
cargo fmt --check
```

The release and Continuous Integration (CI) crates name their test target `integration`.
The sandbox preset module needs `deploy-cloudflare-cli`.
The baseline default-feature Clippy run fails on open issues #1971, #1973, #1978 and #1979.
Use `--no-deps`; `foundation_macros` has a separate open lint finding.

The worker adds the exact test names. The new tests must fail before the fix.

## Tasks

- [ ] T1: Add the five-value target enum with `libkrun` and the two Cloudflare names.
- [ ] T2: Change `Catalog.presets` to `BTreeMap<PresetTarget, Vec<PresetEntry>>`.
- [ ] T3: Split `PresetArtifacts` into the five variants.
- [ ] T4: Change `resolve_preset` to take the target list and the architecture.
- [ ] T5: Remove the native Cloudflare guard. Dispatch the target before the resolver.
- [ ] T6: Add the Cloudflare preset path for the `cloudflareworker` and `cloudflarecontainer` lists.
- [ ] T7: Add `--with-cf-access`. Default the deployment to no Access.
- [ ] T8: Update the specification 100 plan and requirement text. Remove the mandatory Access rule.
- [ ] T9: Update the catalog generator, fixtures, and tests to the map shape.
- [ ] T10: Bump the catalog version to 6 and regroup the entries. Reject versions 4 and 5.
- [ ] T11: Add the live acceptance test. The default form needs the account token. The Access form needs the owner sign-in.
- [ ] T12: Dispatch `DriverId::Libkrun` and stage libkrun preset images on a libkrun-only install.
- [x] T13: Make the external preset producer supply libkrun presets for both architectures.
  The release tasks now package the Worker archive and complete the version 6 set.
- [ ] T14: Replace the program-only catalog test with the agent-preset requirement test.

## Test-first order

1. Add a red test for each target list.
2. Add a red test for a target mismatch.
3. Add a red test for the Cloudflare Worker and container variants.
4. Add a red test for the catalog JSON map shape.
5. Add a red test for the default no-Access path.
6. Add a red test for `--with-cf-access`.
7. Implement the tasks.
8. Run the tests and clippy.

## Risks

- The catalog version change affects the installer and the embedded catalog.
- Versions 4 and 5 stop working. Ship a version 6 catalog with the client upgrade.
- The version 6 rule requires the agent preset and both libkrun presets. The external producer must meet it.
- The Cloudflare container image must be Linux x86-64.
- The live Access test needs a valid owner session.
- Existing Access deployments keep Access. New deployments default to no Access.
- The project deployer must accept the preset's modules and image.

## Decisions (owner, 2026-12-12)

| Question | Decision |
| --- | --- |
| Catalog compatibility | Reject versions 4 and 5. Write version 6 only. |
| Cloudflare preset keys | Use `cloudflareworker` and `cloudflarecontainer`. One base name can exist as both. |
| Agent preset | Every version 6 catalog includes the agent preset. |
| Cloudflare owner identity | Use `(account identifier, normalized owner email, control-plane name)` in a versioned length-prefixed key. Access remains optional. |
| Access flag | Use `--with-cf-access`. No `--no-cloudflare-access` flag exists, and none is added. |
| Libkrun | `deploy --preset` selects libkrun on a libkrun host. A libkrun-only install stages its preset images. |
| Container program | A container preset does not need a `program` recipe. The image carries the program. |
| Plan change | The `05-cloud-hosts` text change is part of this feature (T8). |
