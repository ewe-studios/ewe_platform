# Desktop Slider acceptance

The [settings checklist](../explorer-coverage/02-settings.md#slider) lists eight examples for [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).
The [desktop tests](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs) exercise each example in local and signed server modes.
The recorded macOS run uses the original filter `slider_review::`.
See the [Slider migration record](../explorer-test-migration/slider.md) for the current filters.

## 15 December 2026

The initial sample has one logarithmic slider. The new tests require signed values, ordered endpoints, reversed capacity, months and temperature.
They also require vertical color channels, copy, playback speed, output level and a shared lock.

The log directory is `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
Lines 58 to 100 of `reference-followup-slider-number-baseline.log` show six failures before implementation.
The previous panel lacks the hue track, volume, remaining storage and formatted playback readout.
The new sample uses public Slider, RangeSlider and Clipboard controls.
The desktop adapter reads vertical tracks from the bottom and displays the single thumb.
The [sample](../../../../backends/foundation_ui/examples/component_explorer/src/panels/settings_samples/sliders.rs) keeps each example independent.

| Example | Expected result |
| --- | --- |
| Default | Each step changes the value by 15. The limits are −255 and 255. |
| Range | The endpoints start at 12 and 45. They can touch and cannot cross. |
| Reverse | The remaining capacity increases from left to right as the stored amount decreases. |
| Duration | The scale spans 0 to 12 months. It labels every second month. |
| Color temperature | Each step changes the temperature by 100 kelvins. |
| Color Picker | The four channels change the color. Copy uses the current hexadecimal value. |
| Playback speed | The pointer midpoint selects normal speed. A keyboard step adds 0.05. |
| Output level | The minimum represents silence. The maximum adds six decibels. |

## Open checks

- Verify the reference tick spacing and temperature gradient after the behavior checks.
- Compare the Options control with the reference menu. The sample currently exposes the Disabled choice beside Options.
- Check actual screen reader speech, color contrast and both reading directions.
- Verify Windows and Linux separately.

## Managed verification

`reference-followup-slider-number-green-compile.log` records the successful build.
Lines 39 to 42 of `reference-followup-slider-number-green.log` confirm the prior keyboard regression passes in both delivery modes.
Lines 43 to 70 record six passes for the new Slider examples in both delivery modes.
Line 72 records 15 passes for the combined NumberInput and Slider checks, with zero failures and zero ignored tests.
