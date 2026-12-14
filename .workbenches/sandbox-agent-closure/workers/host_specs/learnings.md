# host_specs learnings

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

## Linux Arm64 build environment

Kiri runs Linux Arm64 containers and mounts the assigned worktree.
Its container does not expose `/dev/kvm`. The approved Debian 13 nested host is required for guest boot checks.
The `rust:1.98-bookworm` image does not include `rustup`.
Install the pinned toolchain into a temporary cache inside the assigned worktree.
