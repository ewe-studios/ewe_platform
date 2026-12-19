# editors_review

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Independently verify Editor and EditorDiff against locked examples, signed delivery and clean export.

## 1 · verifying

Signed action checks for both panels are ready. Clean gallery export includes both provisional patches. The targeted review build waits for Cargo.

Evidence: .artefacts/editors-review/review.log

## 2 · verifying

Both signed tests pass. Each compares the delivered text to the agreed fixtures. The pointer probe reproduced the drag error and full width. The revised probe checks the nearest text boundary and painted caret.

Evidence: .artefacts/editors-review/signed2.log

## 3 · verifying

The revised Local and Server probe passes. Dragging 72, replacing it with 84, increasing the size and undoing all work. The caret matches the painted boundary. We removed the probe from the clean export before the combined replay.

Evidence: .artefacts/editors-review/probe.log

## 4 · completed

The clean export matches all 46 staged files. Six desktop tests and two signed tests pass. Options fits one line at 640, 1078 and 1320 points. The private tests leave no changes in the export.

Evidence: .artefacts/editors-review/clean-replay.log
