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
