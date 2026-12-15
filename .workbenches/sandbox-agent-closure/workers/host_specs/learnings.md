# host_specs learnings

## PR 2438 strict Clippy failures

The hosted Audit found large futures in Docker build setup, a redundant TLS closure, and a large Worker index enum variant. Box the large future and enum payload, and pass the TLS coordinate method directly.
The Firecracker recovery test had many style lints and used wall-clock deadlines. Split setup and assertions into helpers, use the injected monotonic clock, and keep assertions explicit.
Some deployment registry profiles did not include the pool test module. Gate that module with the features that enable its callers.
The stalled export fixture is used by the image import cancellation test. It is unused only in the Docker-only profile without `images`.
Gate the enum variant, iterator, and match arm with the `images` feature. This keeps that profile clean and preserves the image import test.
The accepted-create label is used only by code gated to WebAssembly or `testing`. Apply the same gate to the constant so the Cloudflare-only profile remains clean.
An exhaustive Clippy profile can reveal a later feature failure after an earlier one is fixed. Record each feature combination and keep separate issues for unrelated failures.
Run each exact feature profile after the fix. A single default profile does not cover the deployment, Worker, Firecracker, and Docker test configurations.
The private firmware helper needs a fallible return only when the control runtime can report missing installed firmware. Gate the helper and its callers with those features. Use `None` directly in other feature sets. This keeps runtime errors and avoids an unnecessary `Result` in the `libkrun`-only build.

## Sandbox 0.0.10 release candidate

The `foundation_sandbox` path dependencies used a `0.0.9` version range.
Cargo rejected version `0.0.10` until both dependent manifests changed.
The root and four embedded lockfiles also record the local package version.

The pinned Mac package script builds a static Linux Arm64 guest before it builds the macOS operator.
Its macOS archive passes the internal checksum, install, driver probe, and entitlement checks.
Ad-hoc code signing verifies the hypervisor entitlement. It does not sign the release manifest.

The GitHub release API creates an unpublished draft without creating a Git tag.
The remote archive can be downloaded and hashed to verify the upload.
Replace draft assets if their source revision changes before approval.

## Offline version 6 catalog proof

The focused release-tool fixture builds seven preset rows and checks the version 6 catalog offline.
It uses fixture archives and digest-pinned image references. It proves catalog structure only.
A manual `sandbox_only` run skips image staging and version 6 catalog generation.
The release still needs owner-issued push-only registry access and a successful stable-tag workflow run.

## Linux Arm64 build environment

Kiri runs Linux Arm64 containers and mounts the assigned worktree.
Its container does not expose `/dev/kvm`. The approved Debian 13 nested host is required for guest boot checks.
The `rust:1.98-bookworm` image does not include `rustup`.
Install the pinned toolchain into a temporary cache inside the assigned worktree.

## Embedded installer fixture socket mode

The embedded installer fixture uses a nonblocking listener. Accepted streams inherit that mode.
Switch accepted streams to blocking mode before reading requests. This avoids transient `WouldBlock` errors that appear as fixture download timeouts.
