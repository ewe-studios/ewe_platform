# Desktop Stepper review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Stepper checklist](../explorer-coverage/03-forms.md#stepper).
The [plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) requires the current step to survive a change of orientation.

The shared macOS runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
Both tests fail before implementation in `reference-followup-toggle-stepper-avatar-progress-baseline.log`.
Lines 58–61 show the initial step mismatch. Lines 66–69 show the missing Medium choice.
See [findings](learnings.md). The shared build completes in `reference-followup-final-controls-green-compile.log`.

The [panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/forms_samples.rs#L1481) uses four public Stepper controls.
Local mode runs actions on the device. Signed Server mode sends signed view state to an in-process service.

| Check | Scope |
| --- | --- |
| [Selection](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L62) | Check all initial choices, pointer and keyboard input, descriptions, disabled accessibility flags, orientation changes and reset. |
| [Size](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L120) | Check four sizes at 640 × 760 and 1320 × 1000. Measure the first indicator and check all horizontal bounds. |

The Rust formatter reports no differences in the panel or test file. The local links in these records resolve.
Both Stepper checks pass on macOS in both modes. See line 12 of `reference-followup-stepper-green.log`.
The prior Stepper panel check also passes. See `reference-followup-final-controls-regression.log`.
The preview shows the first group. Preview navigation and spoken feedback remain open.
The panel uses direct buttons for the toolbar choices and Unicode symbols for icons.
Check reference menus, icon appearance, centered text, spacing and both themes separately.
