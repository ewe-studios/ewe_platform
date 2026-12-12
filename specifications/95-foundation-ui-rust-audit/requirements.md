---
description: "Complete the warning-free Foundation UI Rust audit transferred from Specification 69."
status: "in-progress"
priority: "medium"
created: 2026-11-29
has_features: false
has_fundamentals: false
builds_on: "specifications/completed/69-foundation-ui-v2"
---

# Specification 95. Foundation UI Rust audit

## Terms

- Continuous integration (CI) runs the repository checks on a hosted worker.
- User acceptance test (UAT) is the Rust profile used for this audit.
- A recipe pairs a package with its compile options. A crate is a Rust compilation unit in that package.

## Scope

The owner closes Specification 69 and transfers its unfinished warning-free Rust checks here.
The [original criterion](../completed/69-foundation-ui-v2/requirements.md#9-success-criteria-spec-wide) remains the audit input.
The [tracking issue](https://github.com/ewe-studios/ewe_platform/issues/1389) records the remaining work.

The inventory uses the feature metadata, Feature 12's check loop, and source changes from the UI implementation.
It includes the Rust source and test owners changed by the merged delivery.
Formatting and source changes in shared owners are included. Unrelated manifest-only version updates are outside this inventory.
The table covers workspace packages. The four standalone examples have separate checks below.
The table uses each package's configured CI lint recipes. It uses the test recipes when the package has no lint override.

## Reproduce the checks

Use the repository's pinned Rust toolchain, workspace lock, and shared target.
Run each package and option pair separately to preserve its own feature selection.

```sh
export CARGO_TARGET_DIR=/Volumes/Outside/cargo-target
cargo check --locked --profile uat -p <package> <options>
cargo clippy --locked --profile uat -p <package> <options> --no-deps -- -D warnings
```

The default row uses no options. A feature list uses `--features "<list>"`.
Rows that start with `--` contain complete Cargo options.
Select the configured operating system for platform-only options.

For a standalone example, replace the package selector with `--manifest-path <directory>/Cargo.toml`.
Set `CARGO_PROFILE_UAT_INHERITS=dev` for the standalone wire example.
The three platform WebAssembly libraries use their declared UAT profile with `--target wasm32-unknown-unknown --lib`.
For Feature 12, also check `foundation_wasm_ui` with `--target wasm32-unknown-unknown`.
Prepare the Todo browser receipt before its host check and lint.

```sh
cargo run --locked --profile uat -p ewe_ui -- browser-prepare --manifest-path examples/ui_todo/Cargo.toml
```

Before reusing a hosted result, compare source, lock, target, features, and command.
Inspect the warning output. A green hosted job may allow warnings.
A hosted build and a direct check have separate command records.

## Results through 12 December 2026

The local source starts at merged master `f7bd8ffa3eaec713a0bbfe9057b7201005bc8c39`.
The Reactor fix is `19aa4de872841f0ca0e34c0212b2670a3fdcfe88`.
Pass means the command exits zero with no warning in its transcript.

| Package | Feature recipe | Check | Clippy |
| --- | --- | --- | --- |
| `ewe_platform` | `default` | Pass | Pass |
| `ewe_ui` | `default` | Pass | Pass |
| `foundation_arrow` | `default` | Pass | Hosted pass |
| `foundation_browser` | `default` | Pass | Pass |
| `foundation_ci` | `default` | Pass | Pass |
| `foundation_ci` | `cloudflare-objects` | Pass | Pass |
| `foundation_codegen` | `default` | Pass | Pass |
| `foundation_codegen` | `javascript` | Pass | Pass |
| `foundation_compact` | `default` | Pass | Hosted pass |
| `foundation_compact` | `crypto-chacha` | Pass | Pass |
| `foundation_connectrpc` | `default` | Pass | Pass |
| `foundation_connectrpc` | `testing` | Pass | Pass |
| `foundation_connectrpc_codegen` | `default` | Pass | Pass |
| `foundation_context` | `default` | Pass | Pass |
| `foundation_core` | `default` | Pass | Pass |
| `foundation_core` | `multi` | Pass | Pass |
| `foundation_core` | `test-clock` | Pass | Pass |
| `foundation_core` | `testing` | Pass | Pass |
| `foundation_core` | `multi,test-clock,vfs-testkit` | Pass | Pass |
| `foundation_db` | `default` | Pass | Pass |
| `foundation_db` | `libsql` | Pass | Pass |
| `foundation_db` | `testing` | Pass | Pass |
| `foundation_http` | `default` | Pass | Pass |
| `foundation_http` | `multi quic ssl` | Pass | Pass |
| `foundation_macros` | `default` | Pass | Pass |
| `foundation_nativeapis` | `default` | Pass | Pass |
| `foundation_nativeapis` | `vfs-object-http` | Pass | Pass |
| `foundation_nativeapis` | `vfs-object-netio` | Pass | Pass |
| `foundation_nativeapis` | `vfs-preload` | Pass | Pass |
| `foundation_nativeapis` | `ipc` | Pass | Pass |
| `foundation_netio` | `default` | Pass | Pass |
| `foundation_netio` | `quic` | Pass | Pass |
| `foundation_openapi` | `default` | Pass | Pass |
| `foundation_packager` | `default` | Pass | Pass |
| `foundation_platform` | `default` | Pass | Pass |
| `foundation_reactor` | `default` | Pass | Pass |
| `foundation_resources` | `mobile-launch,server` | Pass | Pass |
| `foundation_resources` | `browser-package,server` | Pass | Pass |
| `foundation_signals` | `default` | Pass | Pass |
| `foundation_signals` | `--no-default-features --features single_threaded` | Pass | Pass |
| `foundation_signals` | `--no-default-features --features thread_safe` | Pass | Pass |
| `foundation_signals` | `--features thread_safe,valtron` | Pass | Pass |
| `foundation_tasks` | `default` | Pass | Pass |
| `foundation_tasks` | `install,scripts` | Pass | Pass |
| `foundation_testbed` | `default` | Pass | Pass |
| `foundation_testbed` | `vms` | Pass | Pass |
| `foundation_theme` | `default` | Pass | Hosted pass |
| `foundation_theme` | `native-manifest` | Pass | Pass |
| `foundation_ui_components` | `default` | Pass | Pass |
| `foundation_ui_connectrpc` | `default` | Pass | Pass |
| `foundation_ui_gpu` | `default` | Pass | Pass |
| `foundation_ui_http` | `default` | Pass | Pass |
| `foundation_ui_native` | `default` | Pass | Pass |
| `foundation_ui_native` | `app` | Pass | Pass |
| `foundation_ui_native` | `tasks` | Pass | Pass |
| `foundation_ui_project` | `default` | Pass | Pass |
| `foundation_ui_runtime` | `default` | Pass | Pass |
| `foundation_ui_traits` | `default` | Pass | Pass |
| `foundation_ui_wire` | `default` | Pass | Pass |
| `foundation_ui_wire` | `reference` | Pass | Pass |
| `foundation_vectors` | `default` | Pass | Pass |
| `foundation_vectors` | `sql-store` | Pass | Pass |
| `foundation_vectors` | `code-graph` | Pass | Pass |
| `foundation_wasm` | `default` | Pass | Pass |
| `foundation_wasm` | `web` | Pass | Pass |
| `foundation_wasm_ui` | `default` | Pass | Pass |
| `foundation_wasm_ui` | `tasks,build-hook` | Pass | Pass |
| `ui_todo` | `default` | Pass | Pass |

The table records 133 passing direct commands in the inventory of 38 workspace packages.
Three additional hosted lint results bring the total to 136 of 136 commands.

The default Linux all-target Clippy recipes pass for Arrow, Compact, Signals, and Theme.
Three records add coverage. The Signals default direct lint already passes.
Their build steps run `cargo build --all-targets`. They do not add direct check results.
The hosted optional tests leave the optional Clippy rows pending.
[Targeted job transcripts](https://github.com/ewe-studios/ewe_platform/actions/runs/46277099085)

The initial platform check emits four C++ diagnostics.
The shim correction passes the direct check and strict all-target lint with zero warnings.
[Bindings issue 1395](https://github.com/ewe-studios/ewe_platform/issues/1395)

The original Todo check stops at the nested browser target override.
The separate browser producer uses the shared target and writes a debug receipt.
The host check and strict lint consume that receipt and pass with zero warnings.
[Shared target issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396)
The native application interfaces preload recipe requires Linux. The Linux replay passes the test and strict lint recipes with zero warnings.
[Linux preload issue 1237](https://github.com/ewe-studios/ewe_platform/issues/1237)

The direct replay also detects four feature-specific lint findings.
The affected checks pass before the lint corrections.
The CI recipe correction passes strict lint with default features and with `cloudflare-objects`.
The in-memory transport correction passes strict lint with the `testing` feature.
The macOS Mach transport passes strict lint with the `ipc` feature.
The native message suite passes all 10 tests after the send-right correction.
The corrected Mach source passes strict lint with the `ipc` feature.
The virtual file system correction passes strict lint with `vfs-object-http` and `vfs-object-netio`.
All four focused task tests pass.
[CI recipe 1397](https://github.com/ewe-studios/ewe_platform/issues/1397),
[ConnectRPC testing 1400](https://github.com/ewe-studios/ewe_platform/issues/1400),
[Mach IPC 1401](https://github.com/ewe-studios/ewe_platform/issues/1401),
[Mach forwarding 1405](https://github.com/ewe-studios/ewe_platform/issues/1405),
[VFS readiness 1402](https://github.com/ewe-studios/ewe_platform/issues/1402).

| Separate check | Result |
| --- | --- |
| Standalone `examples/wire_text_update` check and strict Clippy | Pass |
| Standalone `examples/platform_android/app-hello` WebAssembly library check and strict Clippy | Pass |
| Standalone `examples/platform_android/app` WebAssembly library check and strict Clippy | Pass |
| Standalone `examples/platform_ios/app` WebAssembly library check and strict Clippy | Pass |
| Feature 12 WebAssembly check | Pass |
| Reactor all-target strict Clippy and test suite | Pass. 22 tests pass. One documentation example stays ignored. |
| Continuous integration planner tests | Pass. 17 tests pass. |
| ConnectRPC in-memory transport test | Pass. One test passes. |
| macOS Mach message tests | Pass. 10 tests pass, including multicast forwarding with shared memory. |
| Virtual file system task tests | Pass. Four tests pass. |

The direct Reactor lint reproduces the error-pattern diagnostic.
The fix nests the two alternatives inside one `Some` pattern. It preserves both error cases.
[Reactor issue 1340](https://github.com/ewe-studios/ewe_platform/issues/1340)

## Linux preload checks

The Linux replay runs both `foundation_nativeapis` recipes with `--features vfs-preload` on Dark Tower.
The test command passes 283 tests. Five documentation tests stay ignored.
The strict all-target Clippy command exits zero with no warning.
The earlier lifetime diagnostics no longer occur.
A hosted build or test result does not replace either required command.
The first test replay found that `write_all_at_async` dropped its staging-directory guard.
The correction keeps the guard alive for the queued write.
[Staging guard issue 2067](https://github.com/ewe-studios/ewe_platform/issues/2067)
[Linux preload issue 1237](https://github.com/ewe-studios/ewe_platform/issues/1237) and [tracking issue 1389](https://github.com/ewe-studios/ewe_platform/issues/1389) close with both transcripts.

The Linux checkout uses its own `target` directory.
The macOS replay used the shared UAT target. Its working logs are in `/Volumes/Outside/tmp/ewe-spec69-section9.uI3Y3A`.
