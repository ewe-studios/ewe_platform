# carousel-wheel

Worktree: Unassigned

Workbench: foundation_ui_platforms

## Assignment

Worker /root/accordion_motion fixes the desktop wheel dispatch failure on the Mac for issue 2789.

## 1 · completed

The live driver releases the surface before wheel dispatch. Both desktop modes finish 12 captures. All 87 native checks and strict lint pass.

Evidence: backends/foundation_ui_native/src/desktop/host/control.rs
