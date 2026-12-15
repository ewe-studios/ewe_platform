# Chart review progress

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks desktop coverage.
The [Chart checklist](../explorer-coverage/06-visuals.md#chart) lists 38 examples in eight groups.
The [historical desktop tests](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs) use a simulated desktop without a visible window.
The historical Chart review included two checks that now have separate current sources:
[painted style geometry](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L271-L357)
now lives in the [simulated desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_simulated_desktop.rs#L9),
and [bar drawing color and opacity](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L359-L391)
now lives in the [drawing check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_drawing.rs#L5).

The shared macOS run uses the working copy based on `be398a401`.
The [Explorer panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/visual_information.rs) uses public chart controls.
It reads the [two annual reports](fixtures/README.md) at compile time.

### Results

The first run fails four Chart checks. The next run passes those four checks and one additional color check.
These results apply only to Chart. Other panels share both runs.

| Test name after `chart_review::` | First run | Verification |
| --- | --- | --- |
| [`chart_groups_keep_reading_order_and_interactive_guides`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L41) | Missing named group | Pass |
| [`chart_styles_change_the_painted_geometry`](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L271) | Missing first pie sector | Pass |
| [`chart_signed_bars_and_radar_keep_prior_week_on_update_and_reset`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L107) | Missing second radar series plot | Pass |
| [`chart_annual_flow_guides_use_the_matching_report`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L182) | Generic flow value of 6 | Pass |
| [`chart_gradients_change_opacity_and_preserve_per_bar_color`](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L359) | Added after implementation | Pass |

The historical first four tests used Local and in-process Server modes.
A guide shows the label and value of a selected mark.

- At widths of 1320 and 640 points, check group order, card placement and positive plot dimensions.
- At 640 points, scroll to all 38 plots. Use Home, Right, Escape and pointer hover.
- Match each first guide with its summary and accessible text. Check all four candle price labels.
- At 640 points, compare the painted shapes for pie, radar, bar, line, area and candlestick variants.
- At 1320 points, check both sides of zero. Update Tuesday from 7 to 9 with pointer and keyboard input.
- Check that the prior radar series stays fixed. Reset the current series and check the preview after Back.
- At 1320 points, check 13 nodes and 12 flows for each year. Follow the annual guides with the keyboard.

The historical additional test checked color and opacity in the public drawing data. It did not run a desktop host.

### Historical evidence and open platform checks

The shared owner keeps the logs under `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-managed-combined.log` records the first four failures.
- `reference-followup-managed-verification.log` records the five passes.
- `reference-followup-managed-final.log` records 73 headless and six integration passes with zero ignored.
  These results include all five Chart tests, the accessible preview guide test and the visual sample outcomes.
- `chart-raster-fragment.rs` contains the temporary capture steps. It is not an image or a test result.

The historical logs below include all five Chart checks.
The desktop filter below applies to the historical review. The public drawing command still applies to the integration target.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- chart_
cargo test --locked -p component_explorer --test integration panels::chart_drawing::chart_gradients_change_opacity_and_preserve_per_bar_color -- --exact
```

Compare light and dark captures at both widths. Check the preview and detail in each mode.
Check the full guide sequence at the wider width. Verify screen reader output, large text and both reading directions.
Verify Linux and Windows separately. Keep the checklist open until review and delivery.

## 16 December 2026

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) moves the three remaining review tests.
The [assertion map](../explorer-test-migration/chart-interactions.md) links every original observation to its replacement.
The registration defines 185 fresh scenarios in each delivery mode and four renderer tests across both modes.
Scoped Rust formatting and a standalone type check pass.
The arm64 macOS desktop build passes all three original tests and the 374 replacements together.
The existing Chart style geometry test passes in that build.
All 522 temporary wrong observations fail at their intended assertions.
Source restoration matches the clean file bytes.
After retirement, the clean build passes all 374 replacements again.
The test list changes from 2,256 to 2,630 and then to 2,627 when it drops the three originals.

The new scenario and renderer filters use the Mac worktree target.

```sh
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance -- chart::desktop::
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance -- chart_integration::
```
