# linux_regression

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Run Linux missing control and wrong window checks against the current driver in Kiri.

## 1 · completed

Kiri runs all four selected Linux desktop checks on an isolated X11 display. They pass in 14.47 seconds. The new test rejects a partial control match and a wrong window. It then finds the original window. No duplicate-node fixture exists.

Evidence: .artefacts/ci2663/linux-observation-tests.patch, .artefacts/ci2663/select-build/inspection-full.log
