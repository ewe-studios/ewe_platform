# number_cases

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate seven NumberInput checks into shared scenarios with a simulated driver. Preserve all observed values and actions under issue 2510.

## 1 · completed

Define NumberInput actions and outcomes in shared rows. Keep window changes and redraw operations in the desktop driver.

Evidence: The static Rust check lists 49 cases per mode. The six initial observations and range focus check remain in setup. Runtime checks follow the details migration.
