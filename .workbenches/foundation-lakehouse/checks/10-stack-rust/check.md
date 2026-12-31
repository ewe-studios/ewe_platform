---
id: stack-rust
trigger: after-feature
order: 10
scope: every Rust crate the feature changes
severity: high
---

# Check 10: The Rust crate builds, lints, and tests

## Purpose

Fail when the changed Rust crate does not format, lint with zero warnings, or pass its tests.
The check also runs every valid feature combination and verifies `tracing` telemetry instrumentation.

## Falsifies

The claim that the changed crate is clean under the project's Rust rules.

## Prerequisites

- A Rust toolchain with the nightly channel that `rust-toolchain.toml` pins.
- `cargo-hack` for the feature sweep. The continuous integration (CI) image provides it.

## Commands

```bash
.workbenches/<name>/checks/10-stack-rust/run.sh <crate>
```

With the crate's feature map:

```bash
.workbenches/<name>/checks/10-stack-rust/run.sh foundation_auth \
  --exclude-features kms-aws,kms-gcp \
  --mutually-exclusive-features server,wasm
```

Verify telemetry instrumentation across every changed crate:

```bash
rg -n "tracing::(info|error|debug|warn|instrument)|#\[.*instrument" <changed-crate-src>
rg -n "println!|eprintln!|dbg!" <changed-crate-src>
```

## Expected observation

- `cargo fmt --check` exits `0`.
- `cargo clippy` exits `0` with no warnings.
- `cargo test` exits `0`.
- `cargo hack check` and `cargo hack test` exit `0` for every valid combination.
- Changed crates use `tracing::{info!, error!, debug!, warn!, instrument}` and `#[tracing::instrument]` so logs, traces, and metrics collect when enabled.
- No ad-hoc `println!`, `eprintln!`, or `dbg!` logging exists outside intentional command-line interface (CLI) output.

## Failure meaning

- A format failure: run `cargo fmt -p <crate>`.
- A clippy warning: fix the warning. Do not add an allow without the owner's agreement.
- A test failure: send the failing test name and output to the worker that owns the feature.
- A powerset failure: the feature map is wrong, or a combination exposes a real bug. Report both.
- A skip with exit `3`: install `cargo-hack` or run the check in the CI image.
- Missing `tracing` instrumentation or ad-hoc logging: send the file and line to the owning worker to instrument with `tracing`.

## Evidence for the fresh agent

Return the command, the exit code, and the last line of each step.
For a failure, return the failing test or warning and the full command output.
