# Desktop Toggle review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) covers the [Toggle checklist](../explorer-coverage/02-settings.md#toggle).
The [plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) calls for exclusive periods and independent formatting.
The shared macOS runner uses a simulated desktop.
Local mode runs actions on the device. Signed Server mode sends signed view state to an in-process service.

## Baseline

The runner stores logs under `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
See `reference-followup-toggle-stepper-avatar-progress-baseline.log`.
The [existing check](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L210) passes in both modes at lines 52–55.
It selects Day, then Week, then Bold and Italic.
All three [new checks](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs) fail before the change.
Lines 74–91 show missing Code, missing Preview and an unselected Week.

## Current checks

The working tree at `e32935962` includes uncommitted [Toggle changes](../../../../backends/foundation_ui/examples/component_explorer/src/panels/settings_samples.rs).
The Rust format check passes for the sample and both test files.
The shared runner compiles the desktop tests in `reference-followup-final-controls-green-compile.log`.
The compiler reports an unused workspace dependency, `foundation_deployment_aws`.
All three Toggle checks pass on macOS in both modes. See line 64 of `reference-followup-toggle-green.log`.
The prior Toggle panel check also passes. See `reference-followup-final-controls-regression.log`.

| Test | What the test checks in each mode |
| --- | --- |
| `single_choices_replace_and_clear_within_their_group` | Week starts pressed. Each period and density replaces its previous selection. A second activation clears the selection. |
| `formatting_and_icon_groups_keep_independent_pressed_values` | At 640 × 760, clicks select the three formats, both icon groups and Favorite. Space clears each option independently. |
| `preview_and_size_changes_survive_navigation_until_reset` | Preview carries into detail. Four sizes change its height. Back retains Favorite. Reset restores the initial values. |
| `panel_toggle_demonstrates_its_outcome` | Day changes to Week. Bold and Italic remain active together. |

## Limits

The [findings](learnings.md) explain how the sample displays icons and sizes.
Check focus return, duplicate actions, assistive activation and spoken feedback.
Compare both widths in light and dark themes. This review has no new captures.
Other hosts and live network delivery remain outside this run.
