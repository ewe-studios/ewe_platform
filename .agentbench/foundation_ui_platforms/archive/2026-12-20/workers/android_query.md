# android_query

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the Android build query and test the output limits for #2676 on the Mac.

## 1 · verifying

A Cargo workspace report exceeds the old one mebibyte compiler message limit. A typed reader now streams each report. The Android regression fails before the fix and passes after it. All 57 native integration tests and both Todo tests pass. The real Android build compiles both architectures. The fixture command waits for the artifact lock.

Evidence: .artefacts/ci2663/query.patch, fixture.patch, query-red.log, query-integration.log, query-todo2.log and query-clippy.log

## 2 · completed

The metadata reader streams one process chunk at a time. It checks command status before using parsed values. The Task runner still limits each compiler message. The Todo test now creates its temporary directory. On macOS the real build stages both libraries for both architectures. Fixture preparation generates both libraries and the Kotlin binding. Strict Clippy passes. All 57 native and two Todo tests pass. The host reports a nonfatal rust-objcopy warning about libLLVM.dylib.

Evidence: .artefacts/ci2663/query.patch, fixture.patch, query-files.log, query-real.log, query-fixture-real.log, query-integration.log, query-todo2.log, query-todo-clippy.log and query-clippy.log
