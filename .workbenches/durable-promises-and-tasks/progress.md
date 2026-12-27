# Progress

## Active unit

Story 1 (`01-core-durable-promises-and-tasks`) — Features 01 and 02 complete and verified.
Pull request: https://github.com/ewe-studios/ewe_platform/pull/3042 (draft, `durable-promises-and-tasks` -> `master`).

## Completed

- **Feature 01 (`01-promise-and-task-lifecycle`)**: complete and verified across macOS, Kiri Linux, WebAssembly, Clippy, and `rustfmt`.
- **Feature 02 (`02-intent-scoped-naming`)**: complete and verified across all hosts:
  - `foundation_compact`: `Blake3Hasher::hash_xof` (`49/49` tests pass on macOS and Kiri Linux).
  - `foundation_core`: `NameLimits`, `CompactId`, `IntentKey`, `NameSegment`, `PromiseName`, `TaskName`, `PromiseHandle`, `CreateOutcome`, `BoundCreateOutcome<S>`, `Waker`-backed `wait_settled`, 5-step creation validation, Resonate-inspired conformance/edge-case matrix (`WF1`–`WF6`, `CS1`–`CS4`, `MT1`–`MT5`), and 9 Criterion benchmarks.
  - Verification: `100/100` `foundation_core` promise tests pass twice in parallel on macOS and once on Kiri Linux (`44` lifecycle + `32` naming + `10` lifecycle units + `12` naming/conformance units + `2` architecture); `7/7` WebAssembly (`wasm32-unknown-unknown`) checks pass; `9/9` benchmark smoke tests pass; `clippy -D warnings` and `cargo fmt --check` pass with zero errors or warnings.

## Next

- Confirm with the owner whether to build the follow-up SQL backend and migrations in `foundation_db` next, mark PR #3042 ready for review, or move to Story 2 (attached documents).
