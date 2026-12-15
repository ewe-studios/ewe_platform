# stepper_split

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate Stepper behavior from renderer checks in both simulated modes. Preserve all original outcomes for story 13.

## 1 · verifying

Stepper supplies 29 shared scenarios and two renderer checks. The suite worker takes responsibility for test execution and the controlled comparison.

Evidence: All 31 fault recipes apply to isolated copies. The source mapping and formatting checks pass. Live test results remain open.

## 2 · completed

Preserve the disabled sequence and size transitions. Check both delivery modes.

Evidence: All 60 revised checks pass on Mac and Linux. Linux rejects all 60 controlled errors. See checks/explorer-test-migration/stepper.md.
