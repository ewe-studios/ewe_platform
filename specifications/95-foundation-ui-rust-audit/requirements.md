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

## Reproduce the checks

Use the repository's pinned Rust toolchain, workspace lock, and shared target.
Run each package and option pair separately to preserve its own feature selection.

```sh
cargo check --locked --profile uat -p <package> <options>
cargo clippy --locked --profile uat -p <package> <options> --no-deps -- -D warnings
```

The default row uses no options. A feature list uses `--features "<list>"`.
Rows that start with `--` contain complete Cargo options.
Select the configured operating system for platform-only options.

For a standalone example, replace the package selector with `--manifest-path <directory>/Cargo.toml`.
Set `CARGO_PROFILE_UAT_INHERITS=dev` for the standalone workspace.
For Feature 12, also check `foundation_wasm_ui` with `--target wasm32-unknown-unknown`.

Before reusing a hosted result, compare source, lock, target, features, and command.
Inspect the warning output. A green hosted job may allow warnings.
A hosted build and a direct check have separate command records.

## Results on 29 November 2026

The local source starts at merged master `f7bd8ffa3eaec713a0bbfe9057b7201005bc8c39`.
The Reactor fix is `19aa4de872841f0ca0e34c0212b2670a3fdcfe88`.
Pass means the command exits zero with no warning in its transcript.

| Package | Feature recipe | Check | Clippy |
| --- | --- | --- | --- |
| `ewe_platform` | `default` | Needs review | Pending |
| `ewe_ui` | `default` | Pass | Pending |
| `foundation_arrow` | `default` | Pass | Hosted pass |
| `foundation_browser` | `default` | Pass | Pending |
| `foundation_ci` | `default` | Pass | Pending |
| `foundation_ci` | `cloudflare-objects` | Pending | Pending |
| `foundation_codegen` | `default` | Pass | Pass |
| `foundation_codegen` | `javascript` | Pass | Pass |
| `foundation_compact` | `default` | Pass | Hosted pass |
| `foundation_compact` | `crypto-chacha` | Pending | Pending |
| `foundation_connectrpc` | `default` | Pass | Pending |
| `foundation_connectrpc` | `testing` | Pending | Pending |
| `foundation_connectrpc_codegen` | `default` | Pass | Pass |
| `foundation_context` | `default` | Pass | Pass |
| `foundation_core` | `default` | Pass | Pass |
| `foundation_core` | `multi` | Pass | Pass |
| `foundation_core` | `test-clock` | Pass | Pass |
| `foundation_core` | `testing` | Pass | Pass |
| `foundation_core` | `multi,test-clock,vfs-testkit` | Pass | Pass |
| `foundation_db` | `default` | Pass | Pass |
| `foundation_db` | `libsql` | Pass | Pass |
| `foundation_db` | `testing` | Pass | Pending |
| `foundation_http` | `default` | Pass | Pending |
| `foundation_http` | `multi quic ssl` | Pending | Pending |
| `foundation_macros` | `default` | Pass | Pending |
| `foundation_nativeapis` | `default` | Pass | Pending |
| `foundation_nativeapis` | `vfs-object-http` | Pending | Pending |
| `foundation_nativeapis` | `vfs-object-netio` | Pending | Pending |
| `foundation_nativeapis` | `vfs-preload` | Pending | Pending |
| `foundation_nativeapis` | `ipc` | Pending | Pending |
| `foundation_netio` | `default` | Pass | Pending |
| `foundation_netio` | `quic` | Pending | Pending |
| `foundation_openapi` | `default` | Pass | Pass |
| `foundation_packager` | `default` | Pass | Pass |
| `foundation_platform` | `default` | Pending | Pending |
| `foundation_reactor` | `default` | Pending | Pending |
| `foundation_resources` | `mobile-launch,server` | Pending | Pending |
| `foundation_resources` | `browser-package,server` | Pending | Pending |
| `foundation_signals` | `default` | Pass | Pass |
| `foundation_signals` | `--no-default-features --features single_threaded` | Pass | Pass |
| `foundation_signals` | `--no-default-features --features thread_safe` | Pass | Pass |
| `foundation_signals` | `--features thread_safe,valtron` | Pass | Pending |
| `foundation_tasks` | `default` | Pending | Pending |
| `foundation_tasks` | `install,scripts` | Pending | Pending |
| `foundation_testbed` | `default` | Pending | Pending |
| `foundation_testbed` | `vms` | Pending | Pending |
| `foundation_theme` | `default` | Pending | Hosted pass |
| `foundation_theme` | `native-manifest` | Pending | Pending |
| `foundation_ui_components` | `default` | Pass | Pass |
| `foundation_ui_connectrpc` | `default` | Pass | Pass |
| `foundation_ui_gpu` | `default` | Pass | Pass |
| `foundation_ui_http` | `default` | Pass | Pass |
| `foundation_ui_native` | `default` | Pass | Pass |
| `foundation_ui_native` | `app` | Pass | Pass |
| `foundation_ui_native` | `tasks` | Pass | Pass |
| `foundation_ui_project` | `default` | Pending | Pending |
| `foundation_ui_runtime` | `default` | Pass | Pass |
| `foundation_ui_traits` | `default` | Pass | Pass |
| `foundation_ui_wire` | `default` | Pass | Pass |
| `foundation_ui_wire` | `reference` | Pass | Pass |
| `foundation_vectors` | `default` | Pass | Pass |
| `foundation_vectors` | `sql-store` | Pass | Pass |
| `foundation_vectors` | `code-graph` | Pass | Pass |
| `foundation_wasm` | `default` | Pending | Pending |
| `foundation_wasm` | `web` | Pending | Pending |
| `foundation_wasm_ui` | `default` | Pending | Pending |
| `foundation_wasm_ui` | `tasks,build-hook` | Pending | Pending |
| `ui_todo` | `default` | Pending | Pending |

The table records 72 passing direct commands in the inventory of 38 workspace packages.

The default Linux all-target Clippy recipes pass for Arrow, Compact, Signals, and Theme.
Three records add coverage. The Signals default direct lint already passes.
Their build steps run `cargo build --all-targets`. They do not add direct check results.
The hosted optional tests leave the optional Clippy rows pending.
[Targeted job transcripts](https://github.com/ewe-studios/ewe_platform/actions/runs/46277099085)

The `ewe_platform` direct check exits zero. Its C++ bindings emit four diagnostics.
The row needs review under the full warning-free criterion.
[Bindings issue 1395](https://github.com/ewe-studios/ewe_platform/issues/1395)

| Separate check | Result |
| --- | --- |
| Standalone `examples/wire_text_update` check and strict Clippy | Pass |
| Standalone `examples/platform_android/app-hello` check and strict Clippy | Pending |
| Standalone `examples/platform_android/app` check and strict Clippy | Pending |
| Standalone `examples/platform_ios/app` check and strict Clippy | Pending |
| Feature 12 WebAssembly check | Pass |
| Reactor all-target strict Clippy and test suite | Pass. 22 tests pass. One documentation example stays ignored. |

The direct Reactor lint reproduces the error-pattern diagnostic.
The fix nests the two alternatives inside one `Some` pattern. It preserves both error cases.
[Reactor issue 1340](https://github.com/ewe-studios/ewe_platform/issues/1340)

## Remaining checks

1. Complete the pending rows. Review diagnostics before substituting any other result.
2. Inspect the matching [pull request checks](https://github.com/ewe-studios/ewe_platform/pull/1384/checks) and the [targeted audit](https://github.com/ewe-studios/ewe_platform/actions/runs/46277099085) logs.
3. Run missing standalone commands and platform-specific recipes on a suitable host.
4. Record warning fixes, results, and remaining exceptions before closing issue 1389.

The local audit uses the shared UAT target. Preserve free storage and the other build lanes.
The working logs are in `/Volumes/Outside/tmp/ewe-spec69-section9.uI3Y3A`.
