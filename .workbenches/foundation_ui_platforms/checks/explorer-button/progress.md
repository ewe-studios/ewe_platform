# Explorer Button acceptance

The approved [desktop plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-reference-examples-after-the-desktop-corrections) defines the Button follow-up.
The [coverage checklist](../explorer-coverage/02-settings.md#button) links each named example to the reference.
[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the remaining component coverage.

## Baseline on 15 December 2026

The baseline at revision `be398a401` fails all four new tests in the desktop headless target.
The missing targets are Default, Primary, the Pressed style section, and the Disabled group choice.
The test log is `detail-shell/calendar-button-input-managed-red-retry.log` under the assigned MacSSD review directory.

## Acceptance checks

| Check | Expected result |
| --- | --- |
| Standard and outline variants | Nineteen independent controls send their named actions. Enter and Space each produce the expected receipt. |
| Shared options | Disabled and Loading each block all nineteen actions. Selected and Compact survive changes to the other options. |
| All reference sections | Twelve sections appear in order. Four rings show their percentages. The final example responds to a pointer click. |
| Group choices | Tab follows the vertical segment order. Single selection replaces the choice. Multiple selection retains independent choices. |
| Sizes | Extra small, Small, Medium, and Large each select one option. Each changes the measured button height at both widths. |
| Save regression | Save starts once, stays unavailable while busy, and completes. The comparison actions keep their own count. |

Run these checks with the assigned worktree Cargo home and target on macOS.

```sh
cargo test --locked --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  button_variants:: panel_button_demonstrates_its_outcome
```

Each new check exercises Local and signed Server actions.
The layout checks use widths of 1320 and 640 points.
Visual proof uses the no-window renderer in light and dark appearance.

## Implementation in review

The desktop detail adds 57 named examples in 12 sections below the existing save example.
The card preview keeps the save example. A drawing-capable desktop host also renders the detail comparisons.
The final Button behavior gate passes four checks in `detail-shell/reference-followup-managed-final.log`.
The checks prove separate activation, disabled and loading behavior, segment order, focus traversal, and a pointer action after scrolling.
Each size choice increases the measured Primary button height at both widths.
The existing save and disabled paint regression tests pass in `detail-shell/reference-followup-managed-verification.log`.
The prepared no-window comparison will run with the other component captures.
