# editor_find

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Finish Story 33 read-only Find controls and tests under issue 2574. Own native editor integration.

## 1 · verifying

I connect Find to the shared matcher. I add headless checks for both modes. The build runs in the assigned checkout.

Evidence: .artefacts/editor-find/find.patch

## 2 · completed

Locked Find passes twice on Mac in Local and in-process Server modes. The tests inspect painted highlights, match counts, arrows, filters, wrapping, dismissal, folding, selection, copy and rejected edits. The scoped patch applies to HEAD. The coordinator owns review and delivery.

Evidence: .artefacts/editor-find/find.patch
