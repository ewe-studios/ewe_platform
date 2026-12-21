# tabs_split

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate tabs acceptance and renderer tests under issue 2510. Preserve all original outcomes for stories 69.

## 1 · verifying

The source and assertion map are ready. The shared suite worker verifies the clean and controlled results.

Evidence: See checks/explorer-test-migration/tabs.md. The isolated fault helper is ready for the combined build.

## 2 · completed

Restore the first selected tab between rows. Preserve failed removal attempts and strict visual order.

Evidence: The Mac and Linux initial runs find the same renderer setup issue. All 59 revised cases and the final focused replay pass. Linux rejects all 247 controlled errors. See checks/explorer-test-migration/tabs.md.
