# macros_build

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Resolve the shared compiler failure from the syn dependency update. Verify the affected package tests on macOS.

## 1 · verifying

The six-file patch reverses only #2626. The macro library now compiles. All 14 direct delegation cases pass on macOS. Cargo is waiting on the shared build lock. Follow-up #2702 tracks the coordinated migration.

Evidence: .artefacts/ci2663/macros-build.patch, .artefacts/ci2663/macros-tree.log, .artefacts/ci2663/macros-standalone.log
