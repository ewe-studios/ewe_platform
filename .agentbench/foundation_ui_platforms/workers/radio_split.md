# radio_split

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate radio acceptance and renderer tests under issue 2510. Preserve all original outcomes for stories 08,09.

## 1 · verifying

The source and assertion map are ready. The shared suite worker verifies the clean and controlled results.

Evidence: See checks/explorer-test-migration/radio.md. The isolated fault helper is ready for the combined build.

## 2 · completed

Separate radio user outcomes from renderer evidence. Preserve the original outcomes and both delivery modes.

Evidence: Mac passes 62 cases. Linux detects 62 controlled errors. See checks/explorer-test-migration/radio.md.
