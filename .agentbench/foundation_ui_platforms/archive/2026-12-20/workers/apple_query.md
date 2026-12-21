# apple_query

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Fix strict Clippy diagnostics in libsql_delta for issue 1257. Preserve behavior and verify on Mac.

## 1 · active

Repair rapid search text loss on iPhone under issue 2568.

## 2 · active

Review stories 02 to 40 against the updated specifications. Verify iPhone search and native SQLite fixes.

## 3 · verifying

The delta_lint assignment covers #2708, #2713 and #2715. All 22 SQLite and seekable cases pass with all features. Strict lint, isolated SQLite and WebAssembly checks run. The iPhone simulator reproduces #2568 with A instead of Avatar. A candidate build runs.

Evidence: .artefacts/ci2663/delta-tests2.log, .artefacts/ci2663/delta-lint.patch, .artefacts/ci2663/apple-query/before.log

## 4 · verifying

SQLite passes 22 checks each for all features and vfs-sqlite alone. WebAssembly and focused strict Clippy pass. The 39-story review records 19 gallery gaps. The iPhone first loses Avatar. The first edit keeps the text but loses results. Serialized search updates fix both. Six unit checks, paced and rapid input, and two repeated rapid checks pass on iOS 27.0. The preview reports the client update fallback. Linux checks for #1812 wait for shared Cargo storage.

Evidence: .artefacts/ci2663/delta-tests2.log, .artefacts/ci2663/delta-tests3.log, .artefacts/ci2663/delta-wasm.log, .artefacts/ci2663/delta-clippy3.log, .artefacts/ci2663/coverage-02.md, .artefacts/ci2663/apple-query/rapid-repeat.log, .artefacts/ci2663/apple-query/after3.log, .artefacts/ci2663/apple-query/unit-run.log, .artefacts/ci2663/ptrace-lint.patch

## 5 · completed

Issue #2568 passes six Swift tests and rapid, clear and paced searches on the iPhone simulator. SQLite passes 22 cases with each feature selection. WebAssembly checks pass. The review of 39 stories records 19 gallery gaps. Strict Linux Clippy passes for the library and both test targets. Both shim tests pass. Kiri reports tracing unavailable. Baseline and final runs pass 23 cases and fail the same 18. Issue #2719 tracks native Linux verification.

Evidence: .artefacts/ci2663/apple-query/unit-run.log, .artefacts/ci2663/apple-query/after3.log, .artefacts/ci2663/apple-query/rapid-repeat.log, .artefacts/ci2663/delta-tests2.log, .artefacts/ci2663/delta-tests3.log, .artefacts/ci2663/delta-wasm.log, .artefacts/ci2663/coverage-02.md, .artefacts/ci2663/ptrace-linux.log, .artefacts/ci2663/ptrace-linux-test-lint.log, .artefacts/ci2663/ptrace-linux-baseline.log, .artefacts/ci2663/ptrace-linux-final.log, .artefacts/ci2663/shim-linux-final.log
