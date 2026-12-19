# icon_repair

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Fix 2643 in the Button icon draft and verify headless tests without weakening any assertion.

## 1 · verifying

The icon draft compiles after it reads artwork before opening the desktop. The focused tests reproduce six failures across both modes. The passive Button changes pass all 43 shared checks. Verify keyboard traversal and artwork in both modes.

Evidence: .artefacts/icon-repair/base.log
