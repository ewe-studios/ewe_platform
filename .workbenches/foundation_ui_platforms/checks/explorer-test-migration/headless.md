# Desktop headless migration inventory

The [original inventory](https://github.com/ewe-studios/ewe_platform/blob/9ebf8482595e9576dc52337887969a0729100e82/.workbenches/foundation_ui_platforms/checks/explorer-test-migration/headless.md) lists 217 test functions.
This inventory keeps 164 original cases in individual rows and maps the other 53 through the migration records below.
The 164 include three layout checks. Earlier rows for the layout checks linked to their replacements.
The DataTable service row lists three replacement checks in one row.
The [acceptance inventory](acceptance.md) and [integration inventory](integration.md) link the replacement source paths.
The [test target](../../../../backends/foundation_ui/examples/component_explorer/Cargo.toml) requires `desktop-headless-acceptance`.
The [package job](../../../../ci/packages.toml) lists the target with that feature.
The [suite root](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs) registers its modules and assembles the simulated desktop host.

- **Both** means the historic test checks Local and in-process Server. The original inventory has 211 such rows.
- **Fixture** means a local host supplies a specific action or view. The original inventory has four such rows.
- **Draw** and **Service** mean a direct component or service call runs without a desktop. The original inventory has one row each.
- **A** means a user outcome or a user-facing constraint. **I** means renderer, fixture, protocol, host, or service integration evidence.
- Story numbers link to the workbench owner records. General catalog and route checks link to the [Explorer plan](../../plans/component-explorer.md#structure).

These are simulated desktop runs on the native build host. Server cases use `build_with_local_service`.
A simulated hit target can prove reachability. Pixels, node fields, and service calls supply integration evidence.
This inventory records source evidence. Platform run results belong in the corresponding verification records.

## Original cases in separate records

| Original checks | Count | Migration record |
| --- | ---: | --- |
| Avatar | 3 | [Avatar](avatar.md) |
| Badge | 5 | [Badge](badge.md) |
| Checkbox | 6 | [Checkbox](checkbox.md) |
| DataTable export | 1 | [Original `datatable_invalid_export_cannot_create_a_file`](https://github.com/ewe-studios/ewe_platform/blob/9ebf8482595e9576dc52337887969a0729100e82/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383) and [Table export](table-export.md) |
| GridLayout | 1 | [Grid Layout](grid-layout.md) |
| Image, including gallery preview | 3 | [Image](image.md) |
| Progress | 4 | [Progress](progress-control.md) |
| Radio | 5 | [Radio](radio.md) |
| Slider | 6 | [Slider](slider.md) |
| Stepper | 2 | [Stepper](stepper.md) |
| Switch | 4 | [Switch](switch.md) |
| Tabs | 10 | [Tabs](tabs.md) |
| Toggle | 3 | [Toggle](toggle.md) |

## Mac discovery and job budget

The final desktop target discovers 3,480 tests after the Sample Route and Settings and Forms migrations.

| Discovery group | Entries |
| --- | ---: |
| Simulated desktop acceptance, Local | 1,607 |
| Simulated desktop acceptance, in-process Server | 1,607 |
| Owned action-frame cases, both modes | 142 |
| Renderer, fixture, service and frame replay | 124 |
| Total | 3,480 |

The 48 original tests retain their inventory rows. The two migrations register 600 shared cases and 24 renderer cases.
The combined run discovers 3,528 tests before removing the originals.

### Earlier Mac discovery

The baseline table records the 2,904 entries before adding the two migrations.

| Discovery group | Entries |
| --- | ---: |
| Simulated desktop acceptance, Local | 1,307 |
| Simulated desktop acceptance, in-process Server | 1,307 |
| Owned action-frame cases, both modes | 142 |
| Renderer, fixture, service and frame replay | 100 |
| Original Sample Routes and Settings and Forms tests | 48 |
| Total | 2,904 |

The owned action-frame cases run named actions and inspect replies. The 142 entries count 71 per mode.
The four keyboard Share outcomes per mode use simulated desktop input. See [Owned outcomes](owned-outcomes.md#action-and-renderer-evidence).


The historical revised Mac target discovered 1,029 tests in 0.03 seconds before retirement.
That count included 655 replacement tests and 32 originals for Checkbox, Radio, Slider, Stepper, Tabs and Toggle.
The historical compiled target discovered 997 tests after removing those 32 registrations.
The desktop target discovered 1,006 tests after the three completed moves and the Badge and GridLayout migrations.
The desktop target discovered 1,024 tests after the Rating and Pagination migrations.
The desktop target discovered 1,072 tests after the Image migration.
The desktop target discovered 1,120 tests after the Button and EditorDiff detail migrations.
The desktop target discovered 1,213 tests after the NumberInput migration.
The desktop target discovered 1,333 tests after the Date Picker migration.
The desktop target discovered 1,454 tests after the Tree migration.
The desktop target discovers 1,562 tests after the Calendar migration.
The desktop target discovers 1,711 tests after the Popover migration.
The desktop target discovers 1,859 tests after the Sidebar migration.
The desktop target discovers 1,951 tests after the Dialog migration.
The desktop target discovers 2,105 tests after the Input migration.
The desktop target discovers 2,256 tests after the DataTable migration.
The desktop target discovers 2,627 tests after the Chart interaction migration.
The desktop target discovers 2,715 tests after the Button variants and Collection Viewports migrations.
The desktop target discovers 2,904 tests after the Message samples, Gallery detail and owned outcome migrations.
These migrations pass 142 action-frame checks, 48 simulated desktop outcome checks and 10 integration checks.
The [Linux run](linux.md) checked all 655 controlled wrong results.
All 655 replacement cases passed on the Mac across the historical clean runs and focused reruns.
Those Mac clean test runs spanned 40 minutes of wall time, including overlap, pauses and rebuilds.
Each component migration record gives its elapsed test times.

The [package job](../../../../ci/packages.toml) allows 105 minutes for the Explorer desktop targets.
An earlier 997-entry suite left 6.32 seconds per entry before the build and the other targets.
Four concurrent Mac processes used about 20 minutes and 37 seconds of processor time for 169 completed cases.
That sample used about 7.3 processor seconds per case. Its serialized estimate for 997 cases was about 122 minutes.
A hosted timing result for the current suite is still open.
[Issue 2519](https://github.com/ewe-studios/ewe_platform/issues/2519) tracks the hosted job time limit.

## Review boundaries

- The [owned outcome migration](owned-outcomes.md) keeps Alert and Pagination observations and their named frame paths.
  The shared `controls_spec` cases have different observations.
- The [shared Tag cases](sample-routes.md) test the existing style toggle and label. The color list and five groups need separate native evidence.
- The [owned Share checks](owned-outcomes.md#action-and-renderer-evidence) preserve file size, access edit, focus and hit targets. The separate Dialog checks preserve the draft.
- [Button detail](button-detail.md) and the [Button variant cases](button-variants.md) both exercise disabled input.
  The Button detail renderer keeps the face comparisons. The variant cases keep their own action evidence.
- [Rating](rating-navigation.md), [Pagination](pagination-navigation.md), and [GridLayout](grid-layout.md) have separate acceptance and renderer checks. Keep the live desktop input checks.
- The [Settings and Forms checks](settings-forms.md) keep the original routes, starting values, reset steps and input methods.
- Native accessibility trees, real operating system input, and delivery over the external signed connection require their own evidence.
- The [retired sample helper](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_outcomes.rs) supplies actions and assertions for the 15 original Sample route tests.

## avatar_review

The [Avatar migration record](avatar.md) maps all three original functions for [Avatar](../../stories/99-avatar/STORY.md)
and [AvatarGroup](../../stories/119-avatar-group/STORY.md).
The desktop headless runner registers Local and in-process Server acceptance cases separately.
It also runs the Avatar renderer checks.

## badge_review

The [Badge migration record](badge.md) maps all five original test functions for [Story 100](../../stories/100-badge/STORY.md).
Its separate Document and Pinned outcome registers through the [Badge acceptance module](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/badge/desktop.rs).
The desktop headless runner discovers Local and in-process Server acceptance cases separately.
It also runs the dedicated Badge renderer checks.

## button_variants

The [Button variants migration](button-variants.md) maps the original assertions to the replacements.
Each mode runs 32 [acceptance cases](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/variants/desktop.rs).
The [renderer checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_variants_simulated_desktop.rs) each exercise both delivery modes.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`button_variants_and_outlines_each_send_their_named_action`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L43) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | Retired. Button variants and outlines each send their named action |
| [`button_variants_keep_disabled_loading_selected_and_compact_independent`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L77) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | Retired. Button variants keep disabled loading selected and compact independent. **I** bounds or layout |
| [`button_reference_sections_have_reachable_named_controls_and_progress`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L144) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | Retired. Button reference sections have reachable named controls and progress. **I** bounds or layout |
| [`button_reference_selection_group_switches_between_single_and_multiple`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L286) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | Retired. Button reference selection group switches between single and multiple |

## Chart interaction retirement

See the mapping from the three retired tests to current checks in the [Chart interaction record](chart-interactions.md).
The desktop target runs 185 shared cases per delivery mode and four renderer checks that exercise both modes.
See the two earlier migrations in the [style record](chart-contracts.md).

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`chart_groups_keep_reading_order_and_interactive_guides`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L40) | [102](../../stories/102-chart/STORY.md), [110](../../stories/110-area-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [112](../../stories/112-line-chart/STORY.md), [113](../../stories/113-pie-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md), [115](../../stories/115-candlestick-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **A** Chart groups keep reading order and interactive guides. **I** Card placement and chart bounds |
| [`chart_signed_bars_and_radar_keep_prior_week_on_update_and_reset`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L106) | [102](../../stories/102-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md) | Both | **A** Update and reset the signed bars and radar without changing the prior week. **I** Accessible summaries and mark positions |
| [`chart_annual_flow_guides_use_the_matching_report`](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L181) | [102](../../stories/102-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **A** Each guide reads the matching annual report and flow. **I** Node rectangles, ribbon points, and summary associations |
| [`chart_styles_change_the_painted_geometry`](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_simulated_desktop.rs#L9) | [102](../../stories/102-chart/STORY.md), [110](../../stories/110-area-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [112](../../stories/112-line-chart/STORY.md), [113](../../stories/113-pie-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md), [115](../../stories/115-candlestick-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **I** Painted chart mark and plot geometry for each style |
| [`chart_gradients_change_opacity_and_preserve_per_bar_color`](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_drawing.rs#L5) | [111](../../stories/111-bar-chart/STORY.md) | Draw | **I** Drawing colors, opacity and mark data |

## checkbox_review

The [Checkbox migration record](checkbox.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## collection_viewports

The [Collection Viewports migration](collection-viewports.md) maps the original assertions to the replacements.
Each mode runs 12 [acceptance cases](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/desktop.rs).
The [renderer check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/collection_viewports_simulated_desktop.rs) exercises both delivery modes.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`collection_viewports_load_and_restore_named_rows_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L40) | [60](../../stories/60-virtual-list/STORY.md), [63](../../stories/63-scrollbar/STORY.md), [68](../../stories/68-data-table/STORY.md) | Both | Retired. Collection viewports load and restore named rows. **I** bounds or layout |
| [`collection_search_and_tree_context_use_named_actions_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L103) | [59](../../stories/59-list/STORY.md), [70](../../stories/70-tree/STORY.md), [92](../../stories/92-empty/STORY.md) | Both | Retired. Collection search and tree context use named actions. **I** bounds or layout |

## datatable_review

The 13 original DataTable checks pass before retirement.
The [DataTable migration record](datatable.md#assertion-map) maps their assertions to the shared cases and renderer checks.
The separate export service cases stay registered.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`datatable_sort_moves_the_key_and_scroll_appends_once`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L68) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable sort moves the key and scroll appends once. **I** bounds or layout |
| [`datatable_preview_keeps_the_generated_file_name_in_detail_and_back`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L143) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable preview keeps the generated file name in detail and back |
| [`datatable_stock_settings_keep_the_selected_record`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L161) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable stock settings keep the selected record |
| [`datatable_navigation_selects_both_coordinates_and_wraps_only_on_request`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable navigation selects both coordinates and wraps only on request. **I** bounds or layout |
| [`datatable_options_change_the_rendered_headers_rows_and_cells`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable options change the rendered headers rows and cells. **I** bounds or layout |
| [`datatable_context_changes_size_and_lazy_loading_stops_at_completion`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable context changes size and lazy loading stops at completion. **I** bounds or layout |
| [`datatable_no_export_destination_reports_an_error`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L291) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export reports a missing destination. **I** Error from the host surface |
| [`datatable_export_writes_current_records_and_rejects_overwrite`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L350) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export honors available state and reports an existing file. **I** Row order, encoding and file contents |
| [`unknown_export_cannot_create_a_file`](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L63), [`export_above_row_limit_cannot_create_a_file`](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L70), [`valid_export_creates_a_file_and_writes_rows`](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L80) | [68](../../stories/68-data-table/STORY.md) | Service | **I** Reject unknown and oversized requests before destination creation; confirm valid output with a positive control |
| [`datatable_record_fifty_survives_scroll_sort_and_keyboard_navigation`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable record fifty survives scroll sort and keyboard navigation. **I** bounds or layout |
| [`datatable_all_size_height_and_capacity_choices_preserve_the_key`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L413) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable all size height and capacity choices preserve the key. **I** bounds or layout |
| [`datatable_scrolling_one_viewport_keeps_the_other_range`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L470) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable scrolling one viewport keeps the other range. **I** bounds or layout |
| [`datatable_wheel_moves_only_the_inner_rows_until_either_edge`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L497) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable wheel moves only the inner rows until either edge. **I** bounds or layout |
| [`datatable_gallery_export_requires_a_destination_and_uses_the_shared_order`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L569) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export needs a destination and uses the displayed order. **I** Captured export contents and host errors |

## datepicker_review

| Original test | Story | Mode | Verification record |
| --- | --- | --- | --- |
| [`partial_range_preserves_the_committed_value_and_other_pickers`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L50) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Partial range preserves the committed value and other pickers. The renderer checks the accessible button state. |
| [`presets_and_clear_work_for_single_and_both_range_pickers`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L100) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Presets and clear work for single and both range pickers. |
| [`disabled_days_reject_input_without_changes`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L144) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Disabled days reject input without changes. The renderer checks the accessible button state. |
| [`date_and_time_editors_apply_changes_independently`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L182) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Date and time editors apply changes independently. |
| [`birthday_limits_apply_to_typed_dates`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L218) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Birthday limits apply to typed dates. |
| [`sizes_preserve_custom_picker_focus_and_value`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L248) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Sizes preserve custom picker focus and value. The renderer checks opener heights at both widths. |
| [`preview_range_survives_navigation`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L278) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | Retired. Preview range survives navigation. |

## desktop_review_details

| Original test | Story | Mode | Verification record |
| --- | --- | --- | --- |
| [`desktop_review_disabled_button_paint_matches_its_activation_state`](https://github.com/ewe-studios/ewe_platform/blob/1839c5803b7d98b71850664bbe81cc1c98e11350/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_details.rs#L26) | [02](../../stories/02-button/STORY.md) | Both | Retired. The [Button detail migration](button-detail.md) records the input, count and scaled paint coverage. |
| [`desktop_review_editor_diff_keeps_labeled_columns_aligned`](https://github.com/ewe-studios/ewe_platform/blob/1839c5803b7d98b71850664bbe81cc1c98e11350/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_details.rs#L68) | [34](../../stories/34-editor-diff/STORY.md) | Both | Retired. The [EditorDiff migration](editor-diff.md) records the labels, gutter actions, wheel input and column geometry. |

### Detail verification on the Mac

Both original tests pass in 171.39 seconds on Apple Silicon.
The 52-case co-run passes in 420.61 seconds. It includes both originals and all 50 replacements.
The revised Button case checks the accumulated count across all four rejected inputs.
Its four registrations pass with the correct observation and fail with the wrong observation.

The controlled run rejects one wrong observation in each of the 50 replacement cases.
It covers 24 Local cases, 24 in-process Server cases and two renderer cases.
After retirement, the same 50 replacements pass in 132.88 seconds.
Discovery lists 1,120 tests and no original detail registrations.

## desktop_review_layout

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| Retired [`desktop_review_rating_keeps_both_final_choices_inside_the_panel`](https://github.com/ewe-studios/ewe_platform/blob/9ebf8482595e9576dc52337887969a0729100e82/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L33) | [12](../../stories/12-rating/STORY.md) | Both | Pointer activation, locked input, keyboard activation, and bounds map to the [Rating replacements](rating-navigation.md). |
| Retired [`desktop_review_pagination_keeps_next_visible_and_operable`](https://github.com/ewe-studios/ewe_platform/blob/9ebf8482595e9576dc52337887969a0729100e82/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L55) | [14](../../stories/14-pagination/STORY.md) | Both | Pointer activation, locked focus, Enter, and bounds map to the [Pagination replacements](pagination-navigation.md). |
| Retired [`desktop_review_badge_pin_leaves_the_attached_text_readable`](https://github.com/ewe-studios/ewe_platform/blob/9ebf8482595e9576dc52337887969a0729100e82/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L129) | [100](../../stories/100-badge/STORY.md) | Both | Historical **I** geometry evidence. Its bounds and separation checks moved to the Badge renderer test. The [Badge migration record](badge.md) maps the separate Document and Pinned user outcome. |

### Rating and Pagination verification on the Mac

Both original functions passed before the migration.
Both originals and all 20 replacements passed together in 50.69 seconds.
The replacements include 18 acceptance registrations and two renderer tests.
Each renderer test checks both delivery modes and both panel widths.

All 20 controlled wrong observations reached their intended assertions.
The renderer tests rejected a left overflow on the locked fifth star in Server mode.
They also rejected a right overflow on editable Next in Local mode.
Both overflow observations occurred at 640 pixels.
Both Pagination Enter cases rejected a wrong editable Next focus result.

With Enter suppressed, both Rating sequences still passed when the fifth star was already selected.
Both four-to-five cases failed because the fifth star stayed clear.
The migration keeps both Rating sequences.
All 20 replacements passed in 68.69 seconds after source restoration and retirement.
Test discovery found 1,024 distinct cases. It found no registrations from the retired module.
The story coverage check reported zero problems across 118 stories.
Scoped Rust formatting and `git diff --check` passed.

## Gallery detail

The [migration record](gallery-detail.md) maps the retired checks below to their current coverage.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`detail_shell_search_and_selection_keep_the_gallery_state`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L24) | [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Detail shell search and selection keep the gallery state. **I** bounds or layout |
| [`detail_shell_keeps_the_heading_fixed_during_example_scroll`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L74) | [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Detail shell keeps the heading fixed during example scroll. **I** bounds or layout |
| [`detail_shell_resize_hides_rail_controls_and_keeps_back_reachable`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L98) | [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Detail shell resize hides rail controls and keeps back reachable. **I** bounds or layout |

## dialog_review

The six original checks passed on macOS before retirement.
The [Dialog migration record](dialog.md) maps their actions and observations to the replacements.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`cancel_restores_each_opener_and_keeps_the_unsent_draft`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L50) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Cancel restores each opener and keeps the unsent draft. **I** rendered accessibility attributes |
| [`untitled_and_restart_dialogs_report_one_choice`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L92) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Untitled and restart dialogs report one choice. **I** bounds or layout |
| [`wheel_reaches_last_row_without_moving_footer_or_focus`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L126) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Wheel reaches last row without moving footer or focus. **I** bounds or layout |
| [`table_selection_and_selectable_text_stay_in_the_current_dialog`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L168) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Table selection and selectable text stay in the current dialog. **I** host effect or error data |
| [`padded_rounded_and_compact_dialogs_keep_actions_in_reach`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L209) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Padded rounded and compact dialogs keep actions in reach. **I** bounds or layout |
| [`modal_traversal_skips_hidden_and_disabled_messages`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L280) | [79](../../stories/79-dialog/STORY.md) | Fixture | **A** Keyboard focus skips hidden and disabled controls. **I** Modal focus order in the host fixture |

## image_review

The [Image migration record](image.md) maps the two former module cases and the former inline gallery case to [Story 104](../../stories/104-image/STORY.md).
The desktop headless runner discovers Local and in-process Server acceptance cases separately.
It runs three renderer cases for geometry, asset resolution and accessibility.
The former chart navigation case also carried renderer evidence for source, asset resolution and accessibility.

## input_examples

The 18 original Input checks pass before retirement.
The [Input migration record](input.md#desktop-behavior-and-rendering) maps their assertions to the shared cases and renderer checks.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`content_types_expose_distinct_labels_and_protect_sensitive_values`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L44) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Content types expose distinct labels and protect sensitive values. **I** rendered accessibility attributes |
| [`search_prefix_and_suffix_preserve_other_values_and_reject_disabled_actions`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L106) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Search prefix and suffix preserve other values and reject disabled actions |
| [`context_commands_target_the_current_input_and_restore_focus`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L139) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Context commands target the current input and restore focus. **I** bounds or layout, host effect or error data |
| [`tokens_keep_identity_through_backspace_restore_and_disabled_state`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L173) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Tokens keep identity through backspace restore and disabled state |
| [`suggestions_filter_and_insert_without_submitting_the_message`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L205) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Suggestions filter and insert without submitting the message. **I** bounds or layout |
| [`token_keyboard_selection_copy_delete_and_undo_keep_identity`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L241) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Token keyboard selection copy delete and undo keep identity. **I** host effect or error data |
| [`list_keys_highlight_a_match_and_submit_unrestricted_text`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L270) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** List keys highlight a match and submit unrestricted text |
| [`suggestion_actions_fit_inside_the_popup_and_accept_pointer_input`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L311) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Suggestion actions fit inside the popup and accept pointer input |

## input_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`escape_and_clear_action_only_empty_the_current_draft`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L9) | [28](../../stories/28-input/STORY.md) | Both | **A** Escape and clear action only empty the current draft. **I** bounds or layout |
| [`correction_preserves_typed_name_and_submits_once`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L80) | [28](../../stories/28-input/STORY.md) | Both | **A** Correction preserves typed name and submits once |
| [`phone_edits_preserve_raw_digits_and_update_the_readout`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L121) | [28](../../stories/28-input/STORY.md) | Both | **A** Phone edits preserve raw digits and update the readout |
| [`formatted_fields_keep_independent_values_and_reject_invalid_edits`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L154) | [28](../../stories/28-input/STORY.md) | Both | **A** Formatted fields keep independent values and reject invalid edits |
| [`locked_fields_ignore_edits_and_password_reveal_preserves_the_draft`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L199) | [28](../../stories/28-input/STORY.md) | Both | **A** Locked fields ignore edits and password reveal preserves the draft. **I** rendered accessibility attributes |
| [`focused_value_tracks_the_selected_field_and_hides_masked_text`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L249) | [28](../../stories/28-input/STORY.md) | Both | **A** Focused value tracks the selected field and hides masked text. **I** rendered accessibility attributes |
| [`default_fields_keep_separate_drafts_and_announce_the_email_role`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L287) | [28](../../stories/28-input/STORY.md) | Both | **A** Default fields keep separate drafts and announce the email role. **I** rendered accessibility attributes |
| [`appearance_examples_are_editable_and_reset_independently_of_the_order`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L316) | [28](../../stories/28-input/STORY.md) | Both | **A** Appearance examples are editable and reset independently of the order |

## input_sizes

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`input_size_options_resize_the_fields_without_submitting_or_resetting`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L8) | [28](../../stories/28-input/STORY.md) | Both | **A** Input size options resize the fields without submitting or resetting |
| [`input_fields_share_a_centered_column_at_both_widths`](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L100) | [28](../../stories/28-input/STORY.md) | Both | **A** Input fields share a centered column. **I** bounds or layout |

## Clipboard and Message samples

The [migration record](message-samples.md) maps the retired checks below to their current coverage.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`named_clipboard_copies_only_the_current_sample_value`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L20) | [46](../../stories/46-clipboard/STORY.md) | Both | **A** Named clipboard copies only the current sample value. **I** host effect or error data |
| [`named_clipboard_rejection_keeps_the_clipboard_and_reports_the_error`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L64) | [46](../../stories/46-clipboard/STORY.md) | Fixture | **A** Report failure and preserve the clipboard. **I** Local action rejection through fixture |
| [`named_message_retry_and_streaming_preserve_the_native_draft_and_viewport`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L84) | [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md) | Both | **A** Named message retry and streaming preserve the native draft and viewport. **I** bounds or layout |

## NumberInput migration

The [NumberInput migration](number-input.md) maps these seven historical checks to 100 replacements.
The separate `settings_forms` quantity check stays active.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`signed_steps_follow_the_last_valid_edit_and_leave_other_entries_alone`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L35) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Signed steps follow the last valid edit and leave other entries alone |
| [`disabled_input_rejects_edits_and_steps`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L60) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Disabled input rejects edits and steps |
| [`suffix_accepts_digits_and_keeps_help_independent`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L82) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Suffix accepts digits and keeps help independent |
| [`range_disables_only_the_outward_step_and_recovers_from_invalid_edits`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L103) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Range disables only the outward step and recovers from invalid edits |
| [`formatted_steps_keep_two_decimal_places_and_stop_at_zero`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L126) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Formatted steps keep two decimal places and stop at zero. **I** rendered accessibility attributes |
| [`steps_change_at_one_without_rounding_drift`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L147) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Steps change at one without rounding drift |
| [`quantity_preview_keeps_its_value_until_reset_at_both_widths`](https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L167) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Quantity preview keeps its value until reset. **I** Field geometry at two widths |

## Owned outcomes

The [migration record](owned-outcomes.md) maps the retired checks below to their current coverage.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`owned_panel_outcomes_and_resets_hold_locally_and_on_the_server`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509) | [68](../../stories/68-data-table/STORY.md), [92](../../stories/92-empty/STORY.md), [59](../../stories/59-list/STORY.md), [14](../../stories/14-pagination/STORY.md), [63](../../stories/63-scrollbar/STORY.md), [67](../../stories/67-table/STORY.md), [70](../../stories/70-tree/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [75](../../stories/75-alert/STORY.md), [76](../../stories/76-alert-dialog/STORY.md), [79](../../stories/79-dialog/STORY.md), [81](../../stories/81-hover-card/STORY.md), [84](../../stories/84-notification/STORY.md), [85](../../stories/85-popover/STORY.md), [86](../../stories/86-progress/STORY.md), [87](../../stories/87-sheet/STORY.md), [88](../../stories/88-shimmer/STORY.md), [89](../../stories/89-skeleton/STORY.md), [90](../../stories/90-spinner/STORY.md), [91](../../stories/91-tooltip/STORY.md), [77](../../stories/77-attachment/STORY.md), [78](../../stories/78-bubble/STORY.md), [46](../../stories/46-clipboard/STORY.md), [80](../../stories/80-diff/STORY.md), [34](../../stories/34-editor-diff/STORY.md), [33](../../stories/33-editor/STORY.md), [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md) | Both | **A** Panel outcomes and reset. **I** Named nodes, classes, action frames and disabled state |
| [`nine_owned_workflow_outcomes_hold_locally_and_on_the_server`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L522) | [59](../../stories/59-list/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [70](../../stories/70-tree/STORY.md), [76](../../stories/76-alert-dialog/STORY.md), [79](../../stories/79-dialog/STORY.md), [84](../../stories/84-notification/STORY.md), [77](../../stories/77-attachment/STORY.md), [82](../../stories/82-message/STORY.md) | Both | **A** Selection retention, interruption, and attachment results. **I** Apply action frames and inspect named nodes |
| [`story_category_has_descriptions_and_survives_back_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L536) | [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Descriptions and category filters survive Back. **I** Apply action frames and inspect named cards |
| [`gallery_share_opens_the_sample_dialog_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L563) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Show file size and close on Cancel. **I** Apply action frames and inspect named nodes |
| [`share_dialog_fits_the_viewport_and_restores_the_opener`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L578) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Close or Escape restores the opener and discards the access edit. **I** Measured widths, positions and hit targets |

## popover_review

The eight original checks retire after the replacements pass in both simulated modes.
The [Popover migration record](popover.md) maps their actions and measurements.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`default_opens_once_and_returns_focus_after_escape_and_click`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L53) | [85](../../stories/85-popover/STORY.md) | Both | **A** Default opens once and returns focus after escape and click. **I** bounds or layout |
| [`form_preserves_the_draft_across_cancel_and_submit`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L73) | [85](../../stories/85-popover/STORY.md) | Both | **A** Form preserves the draft across cancel and submit |
| [`searchable_list_scrolls_and_closes_on_confirm_or_cancel`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L92) | [85](../../stories/85-popover/STORY.md) | Both | **A** Searchable list scrolls and closes on confirm or cancel. **I** bounds or layout, host effect or error data |
| [`only_secondary_click_or_context_key_opens_the_dismiss_action`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L126) | [85](../../stories/85-popover/STORY.md) | Both | **A** Only secondary click or context key opens the dismiss action. **I** bounds or layout |
| [`custom_style_changes_the_background_and_radius`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L165) | [85](../../stories/85-popover/STORY.md) | Both | **A** Custom style changes the background and radius. **I** paint or image data |
| [`async_submenu_replaces_loading_with_three_distinct_actions`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L185) | [85](../../stories/85-popover/STORY.md) | Both | **A** Async submenu replaces loading with three distinct actions. **I** bounds or layout |
| [`boundary_clamps_only_the_bounded_pane_at_both_widths`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L225) | [85](../../stories/85-popover/STORY.md) | Both | **A** Boundary clamps only the bounded pane |
| [`arrow_and_eight_anchors_follow_the_trigger_edges`](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L259) | [85](../../stories/85-popover/STORY.md) | Both | **A** Arrow and eight anchors follow the trigger edges. **I** bounds or layout |

## Progress

The four former Progress tests move to [Progress test migration](progress-control.md).

## radio_review

The [Radio migration record](radio.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## sample_routes

The [migration record](sample-routes.md) maps the retired checks to the current registrations.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`assigned_language_sample_outcomes`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L16) | [47](../../stories/47-label/STORY.md), [58](../../stories/58-layout-direction/STORY.md), [51](../../stories/51-live-region/STORY.md), [107](../../stories/107-theme-colors/STORY.md) | Both | **A** Edit, reset and return from language examples. **I** Named card, target and accessibility checks |
| [`assigned_navigation_sample_outcomes`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L40) | [52](../../stories/52-accordion/STORY.md), [53](../../stories/53-breadcrumb/STORY.md), [54](../../stories/54-collapsible/STORY.md), [55](../../stories/55-dock/STORY.md), [56](../../stories/56-grid-layout/STORY.md), [57](../../stories/57-group-box/STORY.md), [61](../../stories/61-resizable/STORY.md), [64](../../stories/64-separator/STORY.md), [historical Navigation catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md), [65](../../stories/65-sidebar/STORY.md), [66](../../stories/66-status-bar/STORY.md), [69](../../stories/69-tabs/STORY.md), [98](../../stories/98-welcome/STORY.md), [62](../../stories/62-reveal-tab-focus/STORY.md) | Both | **A** Operate, reset and return from navigation examples. **I** Named target, geometry and accessibility checks |
| [`assigned_visual_sample_outcomes`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L59) | [99](../../stories/99-avatar/STORY.md), [100](../../stories/100-badge/STORY.md), [101](../../stories/101-carousel/STORY.md), [102](../../stories/102-chart/STORY.md), [50](../../stories/50-description-list/STORY.md), [103](../../stories/103-icon/STORY.md), [104](../../stories/104-image/STORY.md), [105](../../stories/105-marker/STORY.md), [106](../../stories/106-tag/STORY.md) | Both | **A** Operate, reset and return from visual examples. **I** Named targets, image sources and accessibility attributes |
| [`component_sample_actions_change_their_own_native_targets`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L93) | [102](../../stories/102-chart/STORY.md), [101](../../stories/101-carousel/STORY.md), [54](../../stories/54-collapsible/STORY.md), [historical Navigation catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md) | Both | **A** Component sample actions change their own native targets. **I** bounds or layout, paint or image data |
| [`assigned_story_routes_keep_the_catalog_focus_and_scrolled_position`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L133) | [01](../../stories/01-read-in-my-language/STORY.md), [69](../../stories/69-tabs/STORY.md), [104](../../stories/104-image/STORY.md), [historical Workspace feature](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/features/01-outcome.md) | Both | **A** Assigned story routes keep the catalog focus and scrolled position. **I** bounds or layout, host effect or error data |
| [`reveal_tab_focus_scrolls_fourteen_named_fields_in_both_directions`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L197) | [62](../../stories/62-reveal-tab-focus/STORY.md) | Both | **A** Reveal tab focus scrolls fourteen named fields in both directions |
| [`workspace_narrow_moves_the_same_named_tab_without_an_extra_selection`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L228) | [69](../../stories/69-tabs/STORY.md), [historical Workspace feature](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/features/01-outcome.md) | Both | **A** Workspace narrow moves the same named tab without an extra selection. **I** bounds or layout |
| [`chart_preview_keeps_its_accessible_guides_after_namespacing`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L254) | [102](../../stories/102-chart/STORY.md) | Both | **A** Chart preview keeps its accessible guides after namespacing |
| [`components_back_restores_the_scrolled_image_arrow_and_filter`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L272) | [104](../../stories/104-image/STORY.md), [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Components back restores the scrolled image arrow and filter. **I** bounds or layout, host effect or error data |
| [`image_detail_browses_past_an_unavailable_second_image`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L313) | [104](../../stories/104-image/STORY.md) | Both | **A** Image detail browses past an unavailable second image. **I** paint or image data |
| [`tabs_preview_shows_two_interactive_choices_in_one_row`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L349) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs preview shows two interactive choices in one row. **I** bounds or layout |
| [`language_story_previews_show_the_outcome_specific_examples`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L372) | [01](../../stories/01-read-in-my-language/STORY.md) | Both | **A** Language story previews show the outcome specific examples |
| [`media_samples_fit_their_native_roles_and_story_layout`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L393) | [77](../../stories/77-attachment/STORY.md), [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md), [104](../../stories/104-image/STORY.md) | Both | **A** Media samples fit their native roles and story layout. **I** bounds or layout, paint or image data |
| [`story_review_quantity_cards_match_the_form_and_accepted_limits`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L428) | [31](../../stories/31-number-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Story review quantity cards match the form and accepted limits |
| [`story_review_return_label_tracks_the_language_and_restores_focus`](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L458) | [01](../../stories/01-read-in-my-language/STORY.md), [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Story review return label tracks the language and restores focus. **I** bounds or layout |

## settings_forms

The [migration record](settings-forms.md) maps the retired checks to the current registrations.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`forms_select_all_keeps_its_draft_across_the_preview_and_detail`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L9) | [28](../../stories/28-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Forms select all keeps its draft across the preview and detail |
| [`settings_command_empty_results_keep_the_measured_height_and_return_focus`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L44) | [17](../../stories/17-command/STORY.md), [26](../../stories/26-settings/STORY.md) | Both | **A** Settings command empty results keep the measured height and return focus. **I** bounds or layout |
| [`panel_button_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L114) | [02](../../stories/02-button/STORY.md) | Both | **A** Save starts once despite a second click. Finish ends the save |
| [`panel_checkbox_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L135) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Select one option, select all, then reset to zero |
| [`panel_switch_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L148) | [10](../../stories/10-switch/STORY.md) | Both | **A** One switch changes. The locked switch leaves the accepted count at one |
| [`panel_radio_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L162) | [08](../../stories/08-radio/STORY.md) | Both | **A** Express stays selected after a click on locked Pickup |
| [`panel_settings_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L172) | [26](../../stories/26-settings/STORY.md) | Both | **A** Auto Update turns on. Reset turns it off |
| [`panel_slider_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L191) | [11](../../stories/11-slider/STORY.md) | Both | **A** The Right key increases the logarithmic value above ten |
| [`panel_toggle_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L210) | [05](../../stories/05-toggle/STORY.md) | Both | **A** Week replaces Day. Bold and Italic stay selected together |
| [`panel_toolbar_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L224) | [24](../../stories/24-toolbar/STORY.md) | Both | **A** Bold becomes active. A keyboard-opened menu selects the serif font |
| [`panel_combobox_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L241) | [16](../../stories/16-combobox/STORY.md) | Both | **A** Filter for broccoli and exclude carrot. The click leaves the field without a committed value. **I** bounds or layout |
| [`panel_select_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L254) | [15](../../stories/15-select/STORY.md) | Both | **A** Filter for Pear and confirm the Pear value |
| [`panel_dropdown_button_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L265) | [04](../../stories/04-dropdown-button/STORY.md) | Both | **A** The primary action uses the default export. The nested Report action changes the result |
| [`panel_menu_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L278) | [19](../../stories/19-menu/STORY.md) | Both | **A** Select Search and read its result |
| [`panel_native_menu_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L288) | [23](../../stories/23-native-menu/STORY.md) | Both | **A** The locked item does not run. The nested Report item reports an export |
| [`panel_kbd_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L301) | [18](../../stories/18-kbd/STORY.md) | Both | **A** Read the Plus and Minus endings and an accepted Escape form |
| [`panel_date_picker_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L317) | [38](../../stories/38-date-picker/STORY.md) | Both | **A** A partial range cannot confirm. The complete range crosses into March |
| [`panel_color_picker_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L330) | [40](../../stories/40-color-picker/STORY.md) | Both | **A** Hover preserves the original color. A click commits the red accent |
| [`panel_form_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L348) | [35](../../stories/35-form/STORY.md) | Both | **A** Changing label display preserves the email, biography, and birthday drafts |
| [`panel_input_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L366) | [28](../../stories/28-input/STORY.md) | Both | **A** The same phone edit supplies raw digits and a formatted number |
| [`panel_number_input_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L376) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Repeated increase stops at ten |
| [`panel_otp_input_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L390) | [32](../../stories/32-otp-input/STORY.md) | Both | **A** Read six entered digits. Typing after a locked-field click leaves the count unchanged |
| [`panel_questionnaire_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L402) | [36](../../stories/36-questionnaire/STORY.md) | Both | **A** Report missing detail. Enter detail and read the submitted result |
| [`panel_rating_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L421) | [12](../../stories/12-rating/STORY.md) | Both | **A** Select four stars. A click on a locked group leaves its three-star value |
| [`panel_speech_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L432) | [42](../../stories/42-speech/STORY.md) | Both | **A** Cancel the sample and find no transcript. **I** bounds or layout |
| [`panel_stepper_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L442) | [13](../../stories/13-stepper/STORY.md) | Both | **A** Changing the axis keeps the second step selected |
| [`panel_textarea_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L452) | [29](../../stories/29-textarea/STORY.md) | Both | **A** Chat count updates independently. The Notes draft survives Back |
| [`panel_time_field_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L468) | [39](../../stories/39-time-field/STORY.md) | Both | **A** The Up key changes the appointment seconds. It leaves the locked seconds at zero |
| [`settings_and_forms_workflows_retain_their_six_cases_and_results`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L484) | [10](../../stories/10-switch/STORY.md), [31](../../stories/31-number-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Check three preference and three quantity workflows. Correct invalid quantity and preserve customer name |
| [`catalog_section_tabs_use_arrows_and_manual_activation`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L543) | [69](../../stories/69-tabs/STORY.md), [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Catalog section tabs use arrows and manual activation |
| [`checkbox_related_story_preserves_mixed_state_and_returns_to_its_card`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L568) | [07](../../stories/07-checkbox/STORY.md), [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Checkbox related story preserves mixed state and returns to its card. **I** rendered accessibility attributes |
| [`settings_and_forms_details_use_readable_fields_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L610) | [26](../../stories/26-settings/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Settings and forms details use readable fields. **I** bounds or layout |
| [`catalog_categories_remain_independent_between_sections`](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L641) | [Explorer plan](../../plans/component-explorer.md#structure) | Both | **A** Catalog categories remain independent between sections. **I** bounds or layout |

## Retired Calendar tests

The [Calendar migration record](calendar.md) maps the eleven original tests to the shared scenarios and renderer checks.

| Original test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`panel_calendar_demonstrates_its_outcome`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L317) | [37](../../stories/37-calendar/STORY.md) | Both | **A** March first stays selected after a click on March second |
| [`calendar_travel_preview_retains_the_latest_detail_date`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L674) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar travel preview retains the latest detail date |
| [`calendar_month_navigation_keeps_the_selected_date`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L713) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation keeps the selected date. **I** bounds or layout |
| [`calendar_month_navigation_pickers_keep_selection`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L737) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation pickers keep selection. **I** bounds or layout |
| [`calendar_month_navigation_keeps_reference_examples_independent`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L792) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation keeps reference examples independent. **I** bounds or layout |
| [`calendar_shows_four_ordered_examples_inline`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L830) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar shows four ordered examples inline. **I** bounds or layout |
| [`calendar_single_month_selects_dates_with_keyboard_and_pointer`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L877) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar single month selects dates with keyboard and pointer. **I** bounds or layout |
| [`calendar_multiple_months_scrolls_horizontally_and_keeps_one_date`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L910) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar multiple months scrolls horizontally and keeps one date. **I** bounds or layout, host effect or error data |
| [`calendar_disabled_matcher_blocks_recurring_weekdays`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L991) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar disabled matcher blocks recurring weekdays. **I** rendered accessibility attributes |
| [`calendar_detail_scrolls_to_the_last_date_in_a_narrow_window`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1049) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar detail scrolls to the last date in a narrow window. **I** bounds or layout |
| [`calendar_detail_aligns_weekday_columns_in_two_months`](https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1087) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar detail aligns weekday columns in two months |

## sidebar_review

The eight original checks passed before retirement.
The [Sidebar migration record](sidebar.md) maps their actions and observations to the replacements.

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`sidebar_nested_selection_survives_collapse_preview_and_return`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L82) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar nested selection survives collapse preview and return. **I** bounds or layout |
| [`sidebar_placement_and_modes_keep_the_active_route_reachable`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L114) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar placement and modes keep the active route reachable. **I** bounds or layout |
| [`sidebar_platform_routes_and_locked_items`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L155) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar platform routes and locked items |
| [`sidebar_dynamic_children_and_switch_keep_independent_state`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L220) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar dynamic children and switch keep independent state. **I** bounds or layout, rendered accessibility attributes |
| [`sidebar_project_prompt_creates_one_named_route`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L247) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar project prompt creates one named route. **I** bounds or layout |
| [`sidebar_workspace_summary_and_company_choices`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L268) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar workspace summary and company choices |
| [`sidebar_disclosure_is_independent_of_selection_until_click_to_open`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L295) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar disclosure is independent of selection until click to open. **I** bounds or layout |
| [`sidebar_context_commands_keep_the_route`](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L321) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar context commands keep the route. **I** bounds or layout |

## slider_review

The [Slider migration record](slider.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## stepper_review

The [Stepper migration record](stepper.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## Switch

The [Switch migration record](switch.md) maps the four former tests to the shared scenarios and separate renderer checks.
The desktop target registers Local and in-process Server cases independently.

## tabs_review

The [Tabs migration record](tabs.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## toggle_review

The [Toggle migration record](toggle.md) maps the original tests.
The desktop headless runner discovers Local and in-process Server scenarios separately.
It runs the simulated desktop integration tests in a separate module.

## Retired Tree review

The [Tree migration record](tree.md) maps the eleven retired tests to the shared and renderer checks.

| Test | Story | Mode | Replacement evidence |
| --- | --- | --- | --- |
| [`file_tree_commands_target_the_selected_file_and_dismiss_in_both_modes`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L29) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree commands target the selected file and dismiss. **I** bounds or layout, rendered accessibility attributes |
| [`file_tree_preview_keeps_selection_and_discards_closed_menus`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L91) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree preview keeps selection and discards closed menus. **I** bounds or layout, rendered accessibility attributes |
| [`folder_context_follows_focus_and_escape_returns_to_the_folder`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L134) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder context follows focus and escape returns to the folder. **I** bounds or layout |
| [`secondary_click_targets_the_invoked_row_instead_of_the_previous_selection`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L162) | [70](../../stories/70-tree/STORY.md) | Both | **A** Secondary click targets the invoked row instead of the previous selection. **I** bounds or layout, paint or image data |
| [`folder_menu_excludes_open_and_separates_delete`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L211) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder menu excludes open and separates delete. **I** bounds or layout, rendered accessibility attributes |
| [`folder_row_toggles_on_click_and_space_selects_before_enter_rename`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L236) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder row toggles on click and space selects before enter rename. **I** bounds or layout |
| [`file_tree_appearance_tracks_focus_depth_and_selected_path`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L284) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree appearance tracks focus depth and selected path. **I** bounds or layout, paint or image data |
| [`select_item_replays_root_choices_and_skips_an_empty_tree`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L355) | [70](../../stories/70-tree/STORY.md) | Both | **A** Select item replays root choices and skips an empty tree |
| [`tree_copy_arrows_accept_or_cancel_and_return_focus`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L369) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree copy arrows accept or cancel and return focus. **I** bounds or layout |
| [`tree_commands_count_each_accepted_activation_once`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L415) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree commands count each accepted activation once. **I** bounds or layout |
| [`tree_back_closes_transient_menus_and_keeps_selection`](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L453) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree back closes transient menus and keeps selection. **I** bounds or layout |
