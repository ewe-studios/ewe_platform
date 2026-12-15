# Desktop NumberInput review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks [NumberInput](../explorer-coverage/03-forms.md#numberinput).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) covers the existing quantity example and the six reference cases.
The shared macOS runner uses a simulated desktop.
Local mode runs actions on the device. Signed Server mode sends signed view state to an in-process service.
The working tree uses revision `e32935962` as its base.

## Acceptance tests

[Seven checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs) exercise both delivery modes.
The [original quantity check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L388) tests the upper limit.

| Case | Expected behavior |
| --- | --- |
| Default | Decrease through zero. Step from the last valid signed integer after an incomplete edit. |
| Disabled | Keep 100 after a pointer click, a key press or an action attempt. |
| Suffix | Ignore letters. Open help without changing the number. Start at one after clearing the field. |
| Range | Start at 10. Disable the outward step at 0 and 10. Allow correction after an invalid edit. |
| Number format | Display 1,234.56. Change by 100. Reject a third decimal digit. Stop at zero. |
| Custom style | Move from 0.9 to 1.0 to 1.5 and back. Reset the field. |
| Quantity | Keep the preview value through detail and Back. Reset to eight. Check row bounds at both widths. |

## Results

The shared runner keeps logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
Lines 1–57 of `reference-followup-slider-number-baseline.log` show seven failures before implementation.
Lines 3–38 of `reference-followup-slider-number-green.log` record eight passes in both delivery modes.
The disabled, decimal and preview checks pass at lines 6, 14 and 18.
The preview check measures each reference row at 1320 × 1000 and 640 × 760 pixels.
Range, signed steps, dynamic steps and suffix checks pass at lines 22, 26, 30 and 34.
The original quantity check passes at line 38.
These results apply only to the NumberInput checks in the combined run.
See [lessons](learnings.md).

## Open checks

Check appearance, speech, event counts and exact spacing separately.
The desktop checks do not cover a live network or other hosts.
