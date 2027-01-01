---
id: task-01
status: pending
depends-on: []
blocks: []
---

# Verify the current public operator on physical Windows

## Goal

Install the current public Windows package on a physical Windows client.
Verify authenticated remote sandbox management on Dark Tower.

## Source

- [Specification 100 Feature 01](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/01-operator-and-target/feature.md)
- [Earlier Windows verification](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-windows-package-and-client-verification)
- [Current release gate](../../../../specifications/completed/77-foundation-platform-sandbox/progress.md#local-version-0011-package-verification-on-20-december-2026)
- [Source workbench](../../../sandbox-agent-closure/WORKBENCH.md)
- [Windows client guide](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-enroll-a-linux-host.md#windows-client)
- [Package verification guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#windows-client)

## Prerequisites

- An available physical Windows client and access to Dark Tower.
- The current signed public Windows package and its verification files.
- A ready Linux Docker execution host and approved authenticated route.
- An authorized enrollment invitation and a private test profile.

## Steps

1. Identify the current public release. Verify its package signature and digest.
2. Install the public operator on physical Windows. Record the version and architecture.
3. Check remote installation readiness for Dark Tower through the approved transport.
4. Enroll the client using the Windows client guide.
5. List the host from a fresh client process.
6. Create a named remote Docker sandbox and verify the documented command reply.
7. Write, read, and remove a temporary guest file.
8. Stop the sandbox and confirm its absence from the host list.
9. Remove test credentials, files, listeners and temporary forwards. Preserve existing registrations.

## Acceptance

The installed package comes from the current public release.
The client executes on physical Windows. Dark Tower is the verified execution host.
The authenticated listing, create, command, file operations and stop pass.
Record the version, digest, host, driver, platform, response and cleanup.
Link the safe evidence from progress and update the associated user guide if the steps change.
