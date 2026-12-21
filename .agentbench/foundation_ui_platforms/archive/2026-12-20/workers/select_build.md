# select_build

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the select_build failure from pull request 2673. Verify the hosted command locally.

## 1 · verifying

Mac Clippy passed for all Explorer targets with all features. The clean export includes the coordinated syn correction. All 19 Select cases and both modes remain unchanged. The Linux check runs in the Kiri container.

Evidence: .artefacts/ci2663/select-build/clippy-syn2.log

## 2 · verifying

The Mac passed the hosted all-target, all-feature Clippy command in 4 minutes and 11 seconds. Both changed Select files pass formatting. All 19 scenarios and assertions match the merged source. The clean export applies the shared syn correction. Linux currently compiles dependencies in the Kiri container with the hosted compiler. The patch is ready for parallel hosted verification.

Evidence: .artefacts/ci2663/select-build.patch

## 3 · completed

Strict Clippy passed for all Explorer targets and features on macOS and Linux. The Kiri Linux container used the hosted compiler and finished in 19 minutes and 7 seconds. The Mac took 4 minutes and 11 seconds. All 19 Select scenarios and both modes remain unchanged. Both package formatting checks passed in a separate clean export.

Evidence: .artefacts/ci2663/select-build/fmt-agent-after.log
