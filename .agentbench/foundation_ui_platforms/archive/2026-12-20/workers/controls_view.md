# controls_view

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check Mac desktop rendering for seven approved panels without taking the owner input devices.

## 1 · verifying

Measured seven panels on the simulated Mac desktop at 1141 × 1399. All 68 visible frame edges match the Kit measurements. The checks found no missing visible controls or horizontal overflow. The native hover test and strict lint check are running.

Evidence: .artefacts/ci2663/controls-view/comparison.json

## 2 · completed

All seven Local and signed Server panels match the 68 visible Kit frame edges. All 359 named entries have the same labels and bounds across the two modes. Both native tests pass after the checkbox and switch hover fix. All eight staged files match the verified changes. The inputs worker owns the last lint rerun. The simulated desktop measures bounds and painted rectangles. It does not produce full pixel captures.

Evidence: .artefacts/ci2663/controls-view/comparison.json, .artefacts/ci2663/controls-view/server/comparison.json, .artefacts/ci2663/controls-view/tests.log, .artefacts/ci2663/controls-view/changes.json
