# Task 06, decision 26. Dependency audit on 14 December 2026

Issue [#447](https://github.com/ewe-studios/ewe_platform/issues/447) requires a successful Dependabot run.
The branch has no such result. Keep the issue open.

A lock file records the package versions that Cargo selects.
The Linux release uses the linked operator lock in `ci/package_sandbox.sh`.
The upstream Firecracker lock verifies the source. It does not select the operator packages.

## Checks on macOS

Cargo uses Rust 1.98 as the workspace minimum.
`foundation_testing` inherits that value.
Cargo Audit 0.22.2 reads 1,641 advisories at [RustSec revision 9af89d8](https://github.com/RustSec/advisory-db/commit/9af89d8dc6de67777f9d58b78106c8add835ea2b).
Each audit returns status 1. The counts include all locked packages.

| Lock | Vulnerabilities before and after | Unsound warnings before and after | Yanked packages before and after | Unmaintained warnings |
| --- | --- | --- | --- | --- |
| Workspace | 27 → 27 | 15 → 13 | 5 → 0 | 12 |
| Linked operator | 2 → 2 | 13 → 9 | 3 → 0 | 4 |
| Upstream Firecracker 1.18.0, unchanged | 3 | 1 | 4 | 0 |

The workspace updates `event-listener` and `lru` 0.18.
It replaces the yanked versions of `async-executor`, `fqdn` and the three Serde packages.
The operator updates `event-listener`, `rustix`, Tokio and the three Serde packages.
Its `jwt-simple` 0.12.17 permits `rand` 0.8.8.

The upstream lock matches the digest in `backends/foundation_sandbox/specs/firecracker-release.toml`.
Its three findings concern `serde_json` 1.0.151.
Both Linux operator trees select 1.0.157 for Firecracker.

## Repeat the checks

Run these commands at the worktree root.
The first command prepares the pinned source and applies the release patches.
Locked metadata and both Linux tree checks pass on macOS.
These checks do not execute the Linux operator.

```sh
cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
product=infrastructure/sandbox_firecracker_host
cargo metadata --locked --all-features --format-version 1 > /dev/null
cargo metadata --locked --manifest-path "$product/Cargo.toml" --format-version 1 > /dev/null
cargo tree --locked --manifest-path "$product/Cargo.toml" --target x86_64-unknown-linux-gnu
cargo tree --locked --manifest-path "$product/Cargo.toml" --target aarch64-unknown-linux-gnu
cargo audit --json
cargo audit --no-fetch --json -f "$product/Cargo.lock"
cargo audit --no-fetch --json -f infrastructure/firecracker/Cargo.lock
```

## What remains

- The workspace retains 17 Hickory findings through Deno. Issue [#139](https://github.com/ewe-studios/ewe_platform/issues/139) tracks that dependency.
- The libSQL dependency chain retains one `h2`, two `rustls` and five `rustls-webpki` findings.
- Both locks retain `crypto-bigint` 0.5.5 through `elliptic-curve` 0.13.8.
  [Issue #2317](https://github.com/ewe-studios/ewe_platform/issues/2317) tracks the incompatible authentication dependency changes.
- Only `x25519-dalek` uses `curve25519-dalek` 4.1.3 in both locks.
  [RustSec advisory 2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) excludes its multiplication operation.
  The audit still counts this version.
- Both locks retain nine warnings for `heapless` 0.8 through `smoltcp` 0.12.
  The workspace also retains two warnings for `git2`, one for `lru` 0.16 and one for `rand`.
  Deno requires exactly `rand` 0.8.5.
