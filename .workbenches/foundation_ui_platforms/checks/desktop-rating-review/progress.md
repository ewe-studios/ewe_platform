# Desktop Rating review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Rating examples](../explorer-coverage/03-forms.md#rating).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) defines the component checks.
The working tree starts at `3c43d086c`.

## Acceptance examples

The [five scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/spec.rs) share one [protocol](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/protocol.rs).
Each scenario starts with a fresh application.
Local mode runs actions on the device.
Signed Server mode sends signed actions to a local server.

| Initial state | Action | Expected observation |
| --- | --- | --- |
| Both editable ratings show three stars | Choose four | Both show four. The count increases once. |
| The locked rating shows two stars | Try five | All five controls stay disabled. The value and count stay constant. |
| Both editable ratings show three stars | Choose the third filled star | Both show two. The count increases once. |
| Both editable ratings show three stars | Choose five in green | Only the green value changes. The count increases once. |
| The example uses medium stars | Choose large | All fifteen star controls grow. Values and the count stay constant. |

## Progress

The desktop driver requests a native radio role, selection, bounds and availability.
[Issue 2490](https://github.com/ewe-studios/ewe_platform/issues/2490) tracks missing radio observations.
The first native compilation fails on the missing radio role and enabled state.
The shared runner stores logs under `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
See `controls-spec-native-list.log` lines 72–93.
The observer now reads the radio selection and the enabled property from the host.
Old responses can omit the enabled property.
The driver requires an explicit value before it accepts a disabled rating.
After the observer change, `controls-spec-native-list-observer.log` lines 71–80 list ten Rating checks.
The test list establishes compilation only.
The component checks and the two existing desktop regressions remain open.

## Inspector checks

The three existing inspector checks pass in `gpui-inspection-observer-regression.log`.
They check old checkbox observations, unknown values and capture sampling.
The Swift models and the macOS observer pass type checking in `controls-spec-observer-macos-typecheck-retry.log`.
Rust formatting, Python syntax and scoped whitespace checks pass.

The shared driver requires an isolated desktop runner.
No live operating system has verified the new radio observations yet.
The component remains unchanged until the native examples show the expected failures.
