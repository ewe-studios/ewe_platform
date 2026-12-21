# Desktop NumberInput review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks [NumberInput](../explorer-coverage/03-forms.md#numberinput).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) covers the existing quantity example and the six reference cases.
The shared macOS runner uses a simulated desktop.
Local mode runs actions on the device. Signed Server mode sends signed view state to an in-process service.
The working tree uses revision `e32935962` as its base.

## Acceptance tests

[Seven historical checks](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs) exercise both delivery modes.
The [original quantity check](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L389-L401) tests the upper limit.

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

## 16 December 2026

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) covers the test migration.
The shared acceptance cases use the simulated desktop in Local and in-process Server modes.
Two renderer tests preserve the grouped decimal and the six field measurements.
The [migration record](../explorer-test-migration/number-input.md) maps the historical actions and checks to their current sources.
