# matrix_fix

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Apply individual features and selected combinations to jobs that exceed time limits. Preserve named tests. Verify on the Mac for #2685.

## 1 · completed

Replaced the feature powerset with the approved all-feature default for #2685. Split isolated features and omit aliases that re-enable them. Preserved host and display rules.

Evidence: The 162 package plans and both gates match the reference. All 25 Rust planner tests and 91 script checks passed. Of 157 members, 143 use all features, four split incompatible features and ten use host or role profiles. Combined Authentication exposed #2622. Extra Netio checks are pending.
