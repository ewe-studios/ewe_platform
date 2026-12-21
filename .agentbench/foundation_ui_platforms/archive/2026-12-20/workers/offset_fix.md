# offset_fix

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check the offset case in #2687 and verify stream conformance on the Mac.

## 1 · completed

The shared offset decoder requires decimal digits in both reference fields for #2687. The new test first failed on a space before the underscore. After the fix, all eight parser tests pass. The server returns 400 for offset %20_0. The pinned suite passed seed -734383345 and path 18:0:1:0:10:9:8 with the exact failing offset. All 338 reference server tests passed on macOS.

Evidence: .artefacts/ci2663/durable-full.log
