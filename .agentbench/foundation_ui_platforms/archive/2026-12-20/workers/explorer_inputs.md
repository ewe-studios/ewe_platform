# explorer_inputs

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Implement the approved Rating, Pagination and Select plans on the Mac for #2684.

## 1 · verifying

Rating, Pagination and Select have local and signed action paths in the controls export. Eight initial headless checks pass. Verify size menus, skipped pages and filled star activation.

Evidence: .artefacts/ci2663/inputs-probe.log

## 2 · completed

Rating, Pagination and Select passed nine focused headless tests after layout changes. Three direct interaction probes passed locally and on the signed server. Frame heights and vertical positions match Kit. Width differs by one pixel. The live acceptance targets compile. Strict Clippy passed for all Explorer targets and features in the clean export.

Evidence: .artefacts/ci2663/inputs-view/check-final.log
