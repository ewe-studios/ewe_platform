# Progress: agent RPC and native

## Landed

| Issue | Commit | Result |
|---|---|---|
| #1385 (new finding) | `b785bf46b` | The `vfs-native` build compiles on the pinned nightly. The durable VFS spans are created by hand and attached to the future. |
| #1051 | `656ff2df6` | The history archive writes an authenticated envelope with the injected `KeySealer`; a missing sealer is a typed error; a reader opens the object by key identifier. 7 archive tests pass. |
| #1277 | `c31a4ac8f`, `1a1c7c4c0` | Native preparation and the Android framework build use the configured Cargo target. The framework build reads artifact messages from a direct Cargo build, because Cargo NDK does not print them (regression #1407). A local release build staged both libraries; 7/7 Android task tests and 2/2 Todo Android tests pass. |
| #829 | `9191a9bd3`, `7dcffd2f0`, `1baef10ab`, `2c4f7371e`, `1c51ef7f1`, `c0936cebb`, `f2550cc82` | Bash with fixed low target fds, sources copied to safe fds above 10 before relocation, ten stress scenarios per suite, and the tracer fixes. Native run `46305219990`: 100/100 attempts passed. |
| #1320 | `d05af3296` | The guarded turn answers one `TurnFailed` when the provider stream ends with no terminal event, or ends `Done` with no text. 4/4 `turn_terminal_tests`. |
| #1386 | `202a39e3f` | The Worker host reads the archive KEK secret (hex or base64) and injects `ArchiveSealer` into `Ctx`; a missing or bad key logs and leaves the typed error. 9/9 archive tests. |
| #1393 | `c0936cebb`, `f2550cc82` | Virtual `statx` and `PTRACE_GET_SYSCALL_INFO` stop classification, with the `PTRACE_PEEKDATA` fallback. Non-root diagnose run `46300708640`: 5/5 passed. |

| #1408 | `5d4a34ba8`, `38db1e682` | The Worker reads the Durable Object `container` and `running` getters through `js_sys::Reflect`, so a throwing getter cannot abort the wasm module. The create asks the host probe for the readiness wait, the back-off, the log tail and the restart; a reaping host starts no exit watcher; the stream touch runs per chunk. Zero "Cannot invoke closure from previous WASM instance" lines in the local `wrangler dev` log; 346/346 host tests. |
| #1409 | open | The pinned local `wrangler dev` serves one container Durable Object per isolate. Each of the three container end-to-end tests passes on its own fresh Worker; the whole harness passes 10 and fails 7 on the runtime limit. |

## Open findings

#1409 (`severity: medium`): the local runtime serves one container Durable Object per isolate. #1385, #1386, #1393, #1407 and #1408 are fixed on this branch.

## Local macOS full run (2026-11-30)

Branch `fix/local-full-green` ran `foundation-ci run` for all 141 entries on
macOS. Every package that can run on this host passed. Eight packages have no
macOS runs. The pull request lists each one with its reason.

Three findings:

- #1451 (`severity: high`, fixed): the Docker macro tests of
  `foundation_deployment_platform` connected before the Docker-published port
  was ready. The two declarations now wait for the port (`wait_port = 6379`).
- #1452 (`severity: medium`, fixed): Cargo releases its build locks before the
  doc-test phase, so another worktree could replace the `--extern` files that
  rustdoc read. The runner now starts rustdoc through a wrapper that holds the
  build-directory and build-unit locks. Two packages pass their doc-tests in
  sequence and in parallel, and a competing build waits.
- #1454 (`severity: low`, fixed): the Docker provider test of
  `foundation_deployment_platform` was always ignored, so the synchronous
  `Provider` path had no test run. The test now runs with Docker and prints a
  skip when Docker is absent.
- #1463 (`severity: low`, open): a doc-test that starts its own Cargo build in
  the same target waits for the shared lock that its wrapper holds.

The full result table is in the pull request.

## Next

1. The coordinator merges `fix/ws-sandbox` through its pull request after the full run is green.
2. Report #1409 to cloudflare/workers-sdk with a two-container-Durable-Object reproduction.

## Windows audit checks

The rustdoc test imports the Unix helper only on Unix.
The Amazon Web Services (AWS) Key Management Service (KMS) emulator test requires a Linux Docker engine.
Linux passes nine rustdoc tests and the real emulator key creation and cleanup test.
The next Windows audit checks both fixes.
[Windows rustdoc test build](https://github.com/ewe-studios/ewe_platform/issues/1719)
[Windows Docker engine selection](https://github.com/ewe-studios/ewe_platform/issues/1720)

## Optional features in examples

The ConnectRPC codecs, boxed Repl, and WireGuard mesh examples declare their required features.
Linux checks all three example sets with default features off.
Linux also checks each affected example with its required features on.
[Example feature issue](https://github.com/ewe-studios/ewe_platform/issues/1724)

## Stable runner for its own tests

Both Linux audit paths install the runner outside Cargo's build directory for its own test package.
Workflow lint passes. The Linux profile with no default features passes 56 tests and starts its documentation check.
The full hosted audit remains open.
[Stable runner issue](https://github.com/ewe-studios/ewe_platform/issues/1725)

## Required features in the audit

The audit supplies a single required feature through the feature selection option.
The package run test checks both single features and groups with several alternatives.
A Linux Cargo Hack run accepts the corrected option and checks the core package with std.
[Required feature issue](https://github.com/ewe-studios/ewe_platform/issues/1727)

### Workspace queries during documentation tests

- Allow the Cargo workspace location query during a documentation test.
- Linux passed 11 lock tests and strict Clippy. The broad native application interface documentation test command passed.
- A nested Cargo build still returns the lock conflict before it can wait on its parent.

## Core feature checks

The strict Linux audit compiles all targets with only the standard library feature (std).
All 282 integration tests pass in this mode.
Both producer outcome cases pass with the executor enabled.

## Audit command and test fixtures

The manifest contract command validates the schema and consumer copies.
Both conditional examples pass with all features and without default features.
Six header cases and the overlay case pass without default features in ConnectRPC.
[Issue 1780](https://github.com/ewe-studios/ewe_platform/issues/1780) tracks these failures.

## Check release catalog archives in one pass

The strict lint passes for the release catalog fixture.
All three release tool tests pass on Linux.
[Catalog test lint](https://github.com/ewe-studios/ewe_platform/issues/1809)

## Keep the documentation test runner executable

A package test uses a private copy of the running executable for rustdoc.
The regression replaces the original executable during Cargo metadata.
The documentation test passes and the private copy is removed.
Linux passes strict lint, six unit tests and all 60 integration tests with one and four test threads.
[Runner executable defect](https://github.com/ewe-studios/ewe_platform/issues/1804)
