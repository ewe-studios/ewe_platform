---
id: task-03
status: pending
depends-on: []
blocks: []
---

# Verify the Linux jail and Windows installer packages

## Status

On 21 December 2026, the owner defers hosted package verification. No decision remains open.
This task requires no physical Windows client or offsite network.
It does not block specification 92. Keep the two package results separate.

## Scope and evidence

[Pull request 2831](https://github.com/ewe-studios/ewe_platform/pull/2831) merges the repairs at [cf9f3518](https://github.com/ewe-studios/ewe_platform/commit/cf9f3518b17e4260567b99dec381182e038b197e).
The [local checks](../../../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#local-readiness-repairs) cover driver selection and missing assets.
The [hosted sandbox run](https://github.com/ewe-studios/ewe_platform/actions/runs/50825440053) passes the Firecracker demo.
The [earlier package run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) checks release 0.0.10 before these repairs.
Neither run verifies the new [package assertions](../../../../ci/package_sandbox.sh).

## Hosted workflow effects

The [release workflow](../../../../.github/workflows/release.yaml) supports manual sandbox verification with `sandbox_only` and `linked_firecracker_preview`.
The manual run skips public release publication.
After the package checks pass, the native preset jobs can upload two private images to Docker Hub.
The repository has a private staging destination. This deferral starts no run and uploads no images.

## Acceptance when work resumes

| Check | Required result |
| --- | --- |
| [Linux jail, issue 2825](https://github.com/ewe-studios/ewe_platform/issues/2825) | Without `EWE_SANDBOX_JAIL_ROOT`, the linked Firecracker package rejects the driver check and reports `jail: failed`. |
| [Windows installer, issue 2826](https://github.com/ewe-studios/ewe_platform/issues/2826) | The packaged `install --check` exits with status 1. It requires a configured execution host and names `ewe_sandbox install`. It links to [remote setup](https://ewe-studios.github.io/ewe-sandbox/#host-setup) and omits the old command. |

Use the [readiness guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator) and [Windows client guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#windows-client).
Record the revision, platform, package version, job links, results and cleanup in [progress](../../progress.md).
Record any private image references without credentials.
