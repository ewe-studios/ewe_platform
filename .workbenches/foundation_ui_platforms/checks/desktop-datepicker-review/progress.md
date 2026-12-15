# Desktop DatePicker review

## 16 December 2026

[The migration record](../explorer-test-migration/date-picker.md) maps all seven review tests to their replacements.
The shared specification defines 62 named cases for each simulated desktop mode.
Three renderer tests cover the accessible day buttons and the original two viewport sizes.
The scoped Rust formatting check passes on the Mac.
The shared run and controlled observation checks remain pending.

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [DatePicker checklist](../explorer-coverage/03-forms.md#datepicker).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires tests before implementation.
The shared macOS runner uses a simulated desktop with changes based on `b6f92fda5`.
Local mode runs actions on the device. Signed Server mode sends actions with signed view state to the server.

## Results

All seven new DatePicker checks and the original range check pass in both modes. Other panels have separate results.
The shared run uses test filters. These results cover the eight named tests only.
The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-next-panels-baseline.log` records six failures at lines 21, 27, 33, 67, 93 and 99.
  The original panel lacks the other controls and the change count. Preview navigation passes at line 77.
- `reference-followup-next-panels-checkpoint.log` records the results below.

| Line | Check | Observed result |
| --- | --- | --- |
| 25 | [Date and time](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L182) | The minute and second advance separately. Three hour steps change nine in the morning to noon. Clearing the other fields preserves the minute value. |
| 63 | [Birthday](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L218) | Typed dates at both limits commit. Confirm rejects focus one day outside either limit. |
| 139 | [Disabled dates](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L144) | Eight blocked days reject focus and clicks. Each accessible button reports the date and an unselected state. Four allowed days produce four accepted changes. |
| 147 | [Partial range](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L50) | A click selects 29 February. Confirm stays unavailable until 3 March completes the range. Escape discards a later draft. Focus returns to the opener. |
| 151 | [Presets](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L100) | Three single dates and four periods on each range update the result. Clear restores the prompt. The user can select another range. |
| 155 | [Preview](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L278) | Search finds DatePicker. A confirmed preview range from 29 February to 3 March remains in the detail. |
| 162 | [Sizes](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L248) | At 1320 × 1000 and 640 × 760 pixels, both opener heights increase together through four sizes. Enter confirms 10 March in the plain picker. |
| 331 | [Original range](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L329) | Enter selects 29 February. Confirm rejects focus until the user selects 3 March. The committed result shows both dates. |

## Recorded shared command

The build owner ran this command from the assigned worktree with its configured Cargo storage.
See the current [Switch](../explorer-test-migration/switch.md) and [Checkbox](../explorer-test-migration/checkbox.md) filters.
The `datepicker_review::` filter selects seven checks. The `panel_date_picker_demonstrates_its_outcome` filter selects the original range check.
The command also selects other panels. Their failures do not change the eight individual results above.

```sh
RUST_BACKTRACE=0 cargo test --offline --locked --profile uat -j 1 -p component_explorer --features desktop-headless-acceptance --test desktop_headless --test integration --no-fail-fast -- input_sizes:: datatable_review:: sidebar_review:: image_review:: assigned_visual_sample_outcomes named_image_preview components_back_restores_the_scrolled_image image_detail_browses a_missing_image_keeps_its_description popover_review:: switch_review:: panel_switch_demonstrates_its_outcome checkbox_review::disabled_choices_preserve_both_values_without_actions panels::switch:: checkbox_group_keeps_selection_across_its_related_story datepicker_review:: panel_date_picker_demonstrates_its_outcome --nocapture
```

## Remaining checks

- [ ] Compare light and dark captures at both widths with the [approved layouts](../../design/explorer-review/README.md).
- [ ] Check Back, reset, retained scroll position and the [inspection limits](learnings.md#inspection-limits).
- [ ] Run the same desktop checks on Linux and Windows.
