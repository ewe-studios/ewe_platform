# Desktop headless migration inventory

This inventory covers 217 test functions in `component_explorer --test desktop_headless`.
The [test target](../../../../backends/foundation_ui/examples/component_explorer/Cargo.toml) requires `desktop-headless-acceptance`.
The [package job](../../../../ci/packages.toml) lists the target with that feature.
The [suite root](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs) registers its modules and assembles the simulated desktop host.

- **Both** means a simulated desktop runs the Local application and the Server application through an in-process service. It covers 211 cases.
- **Fixture** means a local host fixture supplies a specific action or view. It covers 4 cases.
- **Draw** and **Service** mean a direct Rust component or service call runs without a desktop. Each covers one case.
- **A** means a user outcome or a user-facing constraint. **I** means renderer, fixture, protocol, host, or service integration evidence.
- Story numbers link to the workbench owner records. A row with several numbers spans their examples. Shell and catalog checks link to Shell.

These are simulated desktop runs on the native build host. Server cases use `build_with_local_service`.
A simulated hit target can prove reachability. Pixels, node fields, and service calls supply integration evidence.
This inventory records source evidence. Platform run results belong in the corresponding verification records.

## Review boundaries

- Alert and Pagination in `owned_outcomes` exercise old named frame actions. The shared `controls_spec` cases have different observations.
  Keep the frame checks until a reviewer maps the visible outcome and the frame evidence to their replacements.
- Tag in `assigned_visual_sample_outcomes` tests the existing style toggle and label. The color list and five groups need separate native evidence.
- Dialog preview and detail overlap across `owned_outcomes` and `dialog_review`. Preserve file size, draft, access edit, focus, and hit targets as separate observations.
- `desktop_review_details` and `button_variants` both check disabled input. Keep their distinct paint and variant action evidence.
- `desktop_review_layout` and shared Rating and Pagination cases overlap at the user outcome. Keep geometry and live desktop input coverage separately.
- `settings_forms` repeats some panel outcomes from control-specific modules. Verify names, routes, initial values, reset, and input methods before retiring any check.
- Native accessibility trees, real operating system input, and delivery over the external signed connection require their own evidence.
- `sample_outcomes.rs` defines assertion and action helpers for `sample_routes.rs`. It registers no test functions.

## avatar_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`remove_and_restore_the_portrait_without_changing_the_other_examples`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L19) | [99](../../stories/99-avatar/STORY.md) | Both | **A** Remove and restore the portrait without changing the other examples. **I** rendered accessibility attributes, paint or image data |
| [`groups_limit_members_and_keep_their_overflow_indicators_separate`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L62) | [119](../../stories/119-avatar-group/STORY.md) | Both | **A** Groups limit members and keep their overflow indicators separate. **I** bounds or layout, paint or image data |
| [`toolbar_resizes_each_example_except_the_two_custom_portraits`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/avatar_review.rs#L94) | [99](../../stories/99-avatar/STORY.md), [119](../../stories/119-avatar-group/STORY.md) | Both | **A** Toolbar resizes each example except the two custom portraits. **I** bounds or layout, paint or image data |

## badge_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`inbox_keeps_the_actual_count_and_the_dot_stays_numberless`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L37) | [100](../../stories/100-badge/STORY.md) | Both | **A** Inbox keeps the actual count and the dot stays numberless |
| [`icons_and_portraits_compare_small_and_capped_counts_in_order`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L59) | [100](../../stories/100-badge/STORY.md) | Both | **A** Icons and portraits compare small and capped counts in order. **I** rendered accessibility attributes |
| [`status_icons_and_nested_badges_keep_each_description`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L86) | [100](../../stories/100-badge/STORY.md) | Both | **A** Status icons and nested badges keep each description. **I** bounds or layout, rendered accessibility attributes |
| [`size_changes_keep_the_two_indicators_apart_and_preserve_colors`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L128) | [100](../../stories/100-badge/STORY.md) | Both | **A** Size changes keep the two indicators apart and preserve colors. **I** bounds or layout, paint or image data |
| [`clearing_unread_messages_hides_only_the_count`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L207) | [100](../../stories/100-badge/STORY.md) | Both | **A** Clearing unread messages hides only the count. **I** bounds or layout, rendered accessibility attributes |

## button_variants

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`button_variants_and_outlines_each_send_their_named_action`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L43) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | **A** Button variants and outlines each send their named action |
| [`button_variants_keep_disabled_loading_selected_and_compact_independent`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L77) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | **A** Button variants keep disabled loading selected and compact independent. **I** bounds or layout |
| [`button_reference_sections_have_reachable_named_controls_and_progress`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L144) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | **A** Button reference sections have reachable named controls and progress. **I** bounds or layout |
| [`button_reference_selection_group_switches_between_single_and_multiple`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L286) | [02](../../stories/02-button/STORY.md), [03](../../stories/03-button-group/STORY.md) | Both | **A** Button reference selection group switches between single and multiple |

## chart_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`chart_groups_keep_reading_order_and_interactive_guides`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L75) | [102](../../stories/102-chart/STORY.md), [110](../../stories/110-area-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [112](../../stories/112-line-chart/STORY.md), [113](../../stories/113-pie-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md), [115](../../stories/115-candlestick-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **A** Chart groups keep reading order and interactive guides. **I** bounds or layout, rendered accessibility attributes |
| [`chart_signed_bars_and_radar_keep_prior_week_on_update_and_reset`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L141) | [102](../../stories/102-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md) | Both | **A** Update and reset the signed bars and radar without changing the prior week. **I** Accessible summaries and mark positions |
| [`chart_annual_flow_guides_use_the_matching_report`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L216) | [102](../../stories/102-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **A** Each guide reads the matching annual report and flow. **I** Node rectangles, ribbon points, and summary associations |
| [`chart_styles_change_the_painted_geometry`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L271) | [102](../../stories/102-chart/STORY.md), [110](../../stories/110-area-chart/STORY.md), [111](../../stories/111-bar-chart/STORY.md), [112](../../stories/112-line-chart/STORY.md), [113](../../stories/113-pie-chart/STORY.md), [114](../../stories/114-radar-chart/STORY.md), [115](../../stories/115-candlestick-chart/STORY.md), [116](../../stories/116-sankey-chart/STORY.md) | Both | **I** Painted chart mark and plot geometry for each style |
| [`chart_gradients_change_opacity_and_preserve_per_bar_color`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L359) | [111](../../stories/111-bar-chart/STORY.md) | Draw | **I** Drawing colors, opacity and mark data |

## checkbox_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`independent_options_accept_one_action_per_input`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L96) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Independent options accept one action per input. **I** rendered accessibility attributes |
| [`project_files_and_workflow_keep_independent_mixed_states`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L169) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Project files and workflow keep independent mixed states. **I** rendered accessibility attributes |
| [`disabled_choices_preserve_both_values_without_actions`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L228) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Disabled choices preserve both values without actions. **I** rendered accessibility attributes |
| [`size_options_resize_the_indicator_without_toggling_it`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L254) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Size options resize the indicator without toggling it. **I** bounds or layout |
| [`terms_link_is_independent_of_acceptance`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L287) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Terms link is independent of acceptance. **I** rendered accessibility attributes, host effect or error data |
| [`links_require_registration_and_a_successful_action`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L350) | [07](../../stories/07-checkbox/STORY.md) | Fixture | **A** Disabled links ignore input. **I** Registration, action rejection and queued link requests |

## collection_viewports

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`collection_viewports_load_and_restore_named_rows_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L40) | [59](../../stories/59-list/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [67](../../stories/67-table/STORY.md), [68](../../stories/68-data-table/STORY.md), [70](../../stories/70-tree/STORY.md) | Both | **A** Collection viewports load and restore named rows. **I** bounds or layout |
| [`collection_search_and_tree_context_use_named_actions_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L103) | [59](../../stories/59-list/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [67](../../stories/67-table/STORY.md), [68](../../stories/68-data-table/STORY.md), [70](../../stories/70-tree/STORY.md) | Both | **A** Collection search and tree context use named actions. **I** bounds or layout |

## datatable_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`datatable_sort_moves_the_key_and_scroll_appends_once`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L68) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable sort moves the key and scroll appends once. **I** bounds or layout |
| [`datatable_preview_keeps_the_generated_file_name_in_detail_and_back`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L143) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable preview keeps the generated file name in detail and back |
| [`datatable_stock_settings_keep_the_selected_record`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L161) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable stock settings keep the selected record |
| [`datatable_navigation_selects_both_coordinates_and_wraps_only_on_request`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable navigation selects both coordinates and wraps only on request. **I** bounds or layout |
| [`datatable_options_change_the_rendered_headers_rows_and_cells`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable options change the rendered headers rows and cells. **I** bounds or layout |
| [`datatable_context_changes_size_and_lazy_loading_stops_at_completion`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable context changes size and lazy loading stops at completion. **I** bounds or layout |
| [`datatable_no_export_destination_reports_an_error`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L291) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export reports a missing destination. **I** Error from the host surface |
| [`datatable_export_writes_current_records_and_rejects_overwrite`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L350) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export honors available state and reports an existing file. **I** Row order, encoding and file contents |
| [`datatable_invalid_export_cannot_create_a_file`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383) | [68](../../stories/68-data-table/STORY.md) | Service | **I** Reject invalid export requests before storage writes |
| [`datatable_record_fifty_survives_scroll_sort_and_keyboard_navigation`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L396) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable record fifty survives scroll sort and keyboard navigation. **I** bounds or layout |
| [`datatable_all_size_height_and_capacity_choices_preserve_the_key`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L426) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable all size height and capacity choices preserve the key. **I** bounds or layout |
| [`datatable_scrolling_one_viewport_keeps_the_other_range`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L483) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable scrolling one viewport keeps the other range. **I** bounds or layout |
| [`datatable_wheel_moves_only_the_inner_rows_until_either_edge`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L510) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Datatable wheel moves only the inner rows until either edge. **I** bounds or layout |
| [`datatable_gallery_export_requires_a_destination_and_uses_the_shared_order`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L582) | [68](../../stories/68-data-table/STORY.md) | Both | **A** Export needs a destination and uses the displayed order. **I** Captured export contents and host errors |

## datepicker_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`partial_range_preserves_the_committed_value_and_other_pickers`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L50) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Partial range preserves the committed value and other pickers. **I** rendered accessibility attributes |
| [`presets_and_clear_work_for_single_and_both_range_pickers`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L100) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Presets and clear work for single and both range pickers |
| [`disabled_days_reject_input_without_changes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L144) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Disabled days reject input without changes. **I** rendered accessibility attributes |
| [`date_and_time_editors_apply_changes_independently`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L182) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Date and time editors apply changes independently |
| [`birthday_limits_apply_to_typed_dates`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L218) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Birthday limits apply to typed dates |
| [`sizes_preserve_custom_picker_focus_and_value`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L248) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Sizes preserve custom picker focus and value. **I** bounds or layout |
| [`preview_range_survives_navigation`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L278) | [38](../../stories/38-date-picker/STORY.md), [37](../../stories/37-calendar/STORY.md), [39](../../stories/39-time-field/STORY.md) | Both | **A** Preview range survives navigation |

## desktop_review_details

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`desktop_review_disabled_button_paint_matches_its_activation_state`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_details.rs#L26) | [02](../../stories/02-button/STORY.md) | Both | **A** Disabled buttons ignore input and Save enables Finish. **I** Scaled paint bounds and background mapping |
| [`desktop_review_editor_diff_keeps_labeled_columns_aligned`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_details.rs#L68) | [34](../../stories/34-editor-diff/STORY.md) | Both | **A** Read both labeled revisions. **I** Column and gutter alignment |

## desktop_review_layout

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`desktop_review_rating_keeps_both_final_choices_inside_the_panel`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L33) | [12](../../stories/12-rating/STORY.md) | Both | **A** Both final choices fit and work. **I** Control and panel geometry |
| [`desktop_review_pagination_keeps_next_visible_and_operable`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L55) | [14](../../stories/14-pagination/STORY.md) | Both | **A** Next is visible and works. **I** Control and panel geometry |
| [`desktop_review_grid_keeps_occupied_cell_and_move_target_inside_the_panel`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L79) | [56](../../stories/56-grid-layout/STORY.md) | Both | **A** Move the occupied cell. **I** Cell and move target geometry |
| [`desktop_review_badge_pin_leaves_the_attached_text_readable`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L129) | [100](../../stories/100-badge/STORY.md) | Both | **A** The attached text stays readable. **I** Bounds and separation |

## detail_shell

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`detail_shell_search_and_selection_keep_the_gallery_state`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L24) | [108](../../stories/108-shell/STORY.md) | Both | **A** Detail shell search and selection keep the gallery state. **I** bounds or layout |
| [`detail_shell_keeps_the_heading_fixed_during_example_scroll`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L74) | [108](../../stories/108-shell/STORY.md) | Both | **A** Detail shell keeps the heading fixed during example scroll. **I** bounds or layout |
| [`detail_shell_resize_hides_rail_controls_and_keeps_back_reachable`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L98) | [108](../../stories/108-shell/STORY.md) | Both | **A** Detail shell resize hides rail controls and keeps back reachable. **I** bounds or layout |

## dialog_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`cancel_restores_each_opener_and_keeps_the_unsent_draft`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L50) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Cancel restores each opener and keeps the unsent draft. **I** rendered accessibility attributes |
| [`untitled_and_restart_dialogs_report_one_choice`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L92) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Untitled and restart dialogs report one choice. **I** bounds or layout |
| [`wheel_reaches_last_row_without_moving_footer_or_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L126) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Wheel reaches last row without moving footer or focus. **I** bounds or layout |
| [`table_selection_and_selectable_text_stay_in_the_current_dialog`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L168) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Table selection and selectable text stay in the current dialog. **I** host effect or error data |
| [`padded_rounded_and_compact_dialogs_keep_actions_in_reach`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L209) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Padded rounded and compact dialogs keep actions in reach. **I** bounds or layout |
| [`modal_traversal_skips_hidden_and_disabled_messages`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L280) | [79](../../stories/79-dialog/STORY.md) | Fixture | **A** Keyboard focus skips hidden and disabled controls. **I** Modal focus order in the host fixture |

## image_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`vector_example_centers_the_bundled_image_inside_the_detail`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/image_review.rs#L35) | [104](../../stories/104-image/STORY.md) | Both | **A** Vector example centers the bundled image inside the detail. **I** bounds or layout, rendered accessibility attributes, paint or image data |
| [`failed_chart_retains_its_description_across_pointer_and_keyboard_navigation`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/image_review.rs#L138) | [104](../../stories/104-image/STORY.md) | Both | **A** Failed chart retains its description across pointer and keyboard navigation |

## input_examples

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`content_types_expose_distinct_labels_and_protect_sensitive_values`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L44) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Content types expose distinct labels and protect sensitive values. **I** rendered accessibility attributes |
| [`search_prefix_and_suffix_preserve_other_values_and_reject_disabled_actions`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L106) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Search prefix and suffix preserve other values and reject disabled actions |
| [`context_commands_target_the_current_input_and_restore_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L139) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Context commands target the current input and restore focus. **I** bounds or layout, host effect or error data |
| [`tokens_keep_identity_through_backspace_restore_and_disabled_state`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L173) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Tokens keep identity through backspace restore and disabled state |
| [`suggestions_filter_and_insert_without_submitting_the_message`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L205) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Suggestions filter and insert without submitting the message. **I** bounds or layout |
| [`token_keyboard_selection_copy_delete_and_undo_keep_identity`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L241) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Token keyboard selection copy delete and undo keep identity. **I** host effect or error data |
| [`list_keys_highlight_a_match_and_submit_unrestricted_text`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L270) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** List keys highlight a match and submit unrestricted text |
| [`suggestion_actions_fit_inside_the_popup_and_accept_pointer_input`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L311) | [28](../../stories/28-input/STORY.md), [30](../../stories/30-input-group/STORY.md) | Both | **A** Suggestion actions fit inside the popup and accept pointer input |

## input_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`escape_and_clear_action_only_empty_the_current_draft`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L9) | [28](../../stories/28-input/STORY.md) | Both | **A** Escape and clear action only empty the current draft. **I** bounds or layout |
| [`correction_preserves_typed_name_and_submits_once`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L80) | [28](../../stories/28-input/STORY.md) | Both | **A** Correction preserves typed name and submits once |
| [`phone_edits_preserve_raw_digits_and_update_the_readout`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L121) | [28](../../stories/28-input/STORY.md) | Both | **A** Phone edits preserve raw digits and update the readout |
| [`formatted_fields_keep_independent_values_and_reject_invalid_edits`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L154) | [28](../../stories/28-input/STORY.md) | Both | **A** Formatted fields keep independent values and reject invalid edits |
| [`locked_fields_ignore_edits_and_password_reveal_preserves_the_draft`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L199) | [28](../../stories/28-input/STORY.md) | Both | **A** Locked fields ignore edits and password reveal preserves the draft. **I** rendered accessibility attributes |
| [`focused_value_tracks_the_selected_field_and_hides_masked_text`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L249) | [28](../../stories/28-input/STORY.md) | Both | **A** Focused value tracks the selected field and hides masked text. **I** rendered accessibility attributes |
| [`default_fields_keep_separate_drafts_and_announce_the_email_role`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L287) | [28](../../stories/28-input/STORY.md) | Both | **A** Default fields keep separate drafts and announce the email role. **I** rendered accessibility attributes |
| [`appearance_examples_are_editable_and_reset_independently_of_the_order`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L316) | [28](../../stories/28-input/STORY.md) | Both | **A** Appearance examples are editable and reset independently of the order |

## input_sizes

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`input_size_options_resize_the_fields_without_submitting_or_resetting`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L8) | [28](../../stories/28-input/STORY.md) | Both | **A** Input size options resize the fields without submitting or resetting |
| [`input_fields_share_a_centered_column_at_both_widths`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L100) | [28](../../stories/28-input/STORY.md) | Both | **A** Input fields share a centered column. **I** bounds or layout |

## message_samples

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`named_clipboard_copies_only_the_current_sample_value`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L20) | [46](../../stories/46-clipboard/STORY.md) | Both | **A** Named clipboard copies only the current sample value. **I** host effect or error data |
| [`named_clipboard_rejection_keeps_the_clipboard_and_reports_the_error`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L64) | [46](../../stories/46-clipboard/STORY.md) | Fixture | **A** Report failure and preserve the clipboard. **I** Local action rejection through fixture |
| [`named_message_retry_and_streaming_preserve_the_native_draft_and_viewport`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L84) | [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md) | Both | **A** Named message retry and streaming preserve the native draft and viewport. **I** bounds or layout |

## mod

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`named_image_preview_carries_its_state_through_detail_and_back`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs#L106) | [104](../../stories/104-image/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Named image preview carries its state through detail and back. **I** bounds or layout, paint or image data |

## number_input_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`signed_steps_follow_the_last_valid_edit_and_leave_other_entries_alone`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L35) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Signed steps follow the last valid edit and leave other entries alone |
| [`disabled_input_rejects_edits_and_steps`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L60) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Disabled input rejects edits and steps |
| [`suffix_accepts_digits_and_keeps_help_independent`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L82) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Suffix accepts digits and keeps help independent |
| [`range_disables_only_the_outward_step_and_recovers_from_invalid_edits`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L103) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Range disables only the outward step and recovers from invalid edits |
| [`formatted_steps_keep_two_decimal_places_and_stop_at_zero`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L126) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Formatted steps keep two decimal places and stop at zero. **I** rendered accessibility attributes |
| [`steps_change_at_one_without_rounding_drift`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L147) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Steps change at one without rounding drift |
| [`quantity_preview_keeps_its_value_until_reset_at_both_widths`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L167) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Quantity preview keeps its value until reset |

## owned_outcomes

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`owned_panel_outcomes_and_resets_hold_locally_and_on_the_server`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509) | [68](../../stories/68-data-table/STORY.md), [92](../../stories/92-empty/STORY.md), [59](../../stories/59-list/STORY.md), [14](../../stories/14-pagination/STORY.md), [63](../../stories/63-scrollbar/STORY.md), [67](../../stories/67-table/STORY.md), [70](../../stories/70-tree/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [75](../../stories/75-alert/STORY.md), [76](../../stories/76-alert-dialog/STORY.md), [79](../../stories/79-dialog/STORY.md), [81](../../stories/81-hover-card/STORY.md), [84](../../stories/84-notification/STORY.md), [85](../../stories/85-popover/STORY.md), [86](../../stories/86-progress/STORY.md), [87](../../stories/87-sheet/STORY.md), [88](../../stories/88-shimmer/STORY.md), [89](../../stories/89-skeleton/STORY.md), [90](../../stories/90-spinner/STORY.md), [91](../../stories/91-tooltip/STORY.md), [77](../../stories/77-attachment/STORY.md), [78](../../stories/78-bubble/STORY.md), [46](../../stories/46-clipboard/STORY.md), [80](../../stories/80-diff/STORY.md), [34](../../stories/34-editor-diff/STORY.md), [33](../../stories/33-editor/STORY.md), [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md) | Both | **A** Panel outcomes and reset. **I** Named nodes, classes, action frames and disabled state |
| [`nine_owned_workflow_outcomes_hold_locally_and_on_the_server`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L522) | [59](../../stories/59-list/STORY.md), [60](../../stories/60-virtual-list/STORY.md), [70](../../stories/70-tree/STORY.md), [76](../../stories/76-alert-dialog/STORY.md), [79](../../stories/79-dialog/STORY.md), [84](../../stories/84-notification/STORY.md), [77](../../stories/77-attachment/STORY.md), [82](../../stories/82-message/STORY.md) | Both | **A** Selection retention, interruption, and attachment results. **I** Apply action frames and inspect named nodes |
| [`story_category_has_descriptions_and_survives_back_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L536) | [108](../../stories/108-shell/STORY.md) | Both | **A** Descriptions and category filters survive Back. **I** Apply action frames and inspect named cards |
| [`gallery_share_opens_the_sample_dialog_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L563) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Show file size and close on Cancel. **I** Apply action frames and inspect named nodes |
| [`share_dialog_fits_the_viewport_and_restores_the_opener`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L578) | [79](../../stories/79-dialog/STORY.md) | Both | **A** Close or Escape restores the opener and discards the access edit. **I** Measured widths, positions and hit targets |

## popover_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`default_opens_once_and_returns_focus_after_escape_and_click`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L53) | [85](../../stories/85-popover/STORY.md) | Both | **A** Default opens once and returns focus after escape and click. **I** bounds or layout |
| [`form_preserves_the_draft_across_cancel_and_submit`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L73) | [85](../../stories/85-popover/STORY.md) | Both | **A** Form preserves the draft across cancel and submit |
| [`searchable_list_scrolls_and_closes_on_confirm_or_cancel`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L92) | [85](../../stories/85-popover/STORY.md) | Both | **A** Searchable list scrolls and closes on confirm or cancel. **I** bounds or layout, host effect or error data |
| [`only_secondary_click_or_context_key_opens_the_dismiss_action`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L126) | [85](../../stories/85-popover/STORY.md) | Both | **A** Only secondary click or context key opens the dismiss action. **I** bounds or layout |
| [`custom_style_changes_the_background_and_radius`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L165) | [85](../../stories/85-popover/STORY.md) | Both | **A** Custom style changes the background and radius. **I** paint or image data |
| [`async_submenu_replaces_loading_with_three_distinct_actions`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L185) | [85](../../stories/85-popover/STORY.md) | Both | **A** Async submenu replaces loading with three distinct actions. **I** bounds or layout |
| [`boundary_clamps_only_the_bounded_pane_at_both_widths`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L225) | [85](../../stories/85-popover/STORY.md) | Both | **A** Boundary clamps only the bounded pane |
| [`arrow_and_eight_anchors_follow_the_trigger_edges`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L259) | [85](../../stories/85-popover/STORY.md) | Both | **A** Arrow and eight anchors follow the trigger edges. **I** bounds or layout |

## progress_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`presets_share_one_value_across_preview_and_detail`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L28) | [86](../../stories/86-progress/STORY.md) | Both | **A** Presets share one value across preview and detail |
| [`loading_keeps_the_upload_value_and_hides_the_analysis_percentage`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L55) | [86](../../stories/86-progress/STORY.md) | Both | **A** Loading keeps the upload value and hides the analysis percentage |
| [`circular_sizes_preserve_the_upload_and_expose_the_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L83) | [86](../../stories/86-progress/STORY.md) | Both | **A** Circular sizes preserve the upload and expose the selection |
| [`cancel_stops_both_displays_and_play_can_finish_again`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L104) | [86](../../stories/86-progress/STORY.md) | Both | **A** Cancel stops both displays and play can finish again |

## radio_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`pickup_keeps_express_and_billing_changes_independently`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L62) | [08](../../stories/08-radio/STORY.md), [09](../../stories/09-radio-group/STORY.md) | Both | **A** Pickup keeps express and billing changes independently. **I** bounds or layout |
| [`tab_returns_to_the_selected_option_and_arrows_skip_pickup`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L96) | [08](../../stories/08-radio/STORY.md), [09](../../stories/09-radio-group/STORY.md) | Both | **A** Tab returns to the selected option and arrows skip pickup |
| [`sizes_apply_to_both_groups_and_keep_their_selections`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L117) | [08](../../stories/08-radio/STORY.md), [09](../../stories/09-radio-group/STORY.md) | Both | **A** Sizes apply to both groups and keep their selections |
| [`preview_and_detail_share_choices_until_reset`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L176) | [08](../../stories/08-radio/STORY.md), [09](../../stories/09-radio-group/STORY.md) | Both | **A** Preview and detail share choices until reset |
| [`desktop_accepts_only_one_optional_radio_description`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L235) | [08](../../stories/08-radio/STORY.md), [09](../../stories/09-radio-group/STORY.md) | Fixture | **I** Validate permitted child nodes and reject duplicate or interactive children |

## sample_routes

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`assigned_language_sample_outcomes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L16) | [47](../../stories/47-label/STORY.md), [58](../../stories/58-layout-direction/STORY.md), [51](../../stories/51-live-region/STORY.md), [107](../../stories/107-theme-colors/STORY.md) | Both | **A** Edit, reset and return from language examples. **I** Named card, target and accessibility checks |
| [`assigned_navigation_sample_outcomes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L40) | [52](../../stories/52-accordion/STORY.md), [53](../../stories/53-breadcrumb/STORY.md), [54](../../stories/54-collapsible/STORY.md), [55](../../stories/55-dock/STORY.md), [56](../../stories/56-grid-layout/STORY.md), [57](../../stories/57-group-box/STORY.md), [61](../../stories/61-resizable/STORY.md), [64](../../stories/64-separator/STORY.md), [108](../../stories/108-shell/STORY.md), [65](../../stories/65-sidebar/STORY.md), [66](../../stories/66-status-bar/STORY.md), [69](../../stories/69-tabs/STORY.md), [98](../../stories/98-welcome/STORY.md), [62](../../stories/62-reveal-tab-focus/STORY.md) | Both | **A** Operate, reset and return from navigation examples. **I** Named target, geometry and accessibility checks |
| [`assigned_visual_sample_outcomes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L59) | [99](../../stories/99-avatar/STORY.md), [100](../../stories/100-badge/STORY.md), [101](../../stories/101-carousel/STORY.md), [102](../../stories/102-chart/STORY.md), [50](../../stories/50-description-list/STORY.md), [103](../../stories/103-icon/STORY.md), [104](../../stories/104-image/STORY.md), [105](../../stories/105-marker/STORY.md), [106](../../stories/106-tag/STORY.md) | Both | **A** Operate, reset and return from visual examples. **I** Named targets, image sources and accessibility attributes |
| [`component_sample_actions_change_their_own_native_targets`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L93) | [102](../../stories/102-chart/STORY.md), [101](../../stories/101-carousel/STORY.md), [54](../../stories/54-collapsible/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Component sample actions change their own native targets. **I** bounds or layout, paint or image data |
| [`assigned_story_routes_keep_the_catalog_focus_and_scrolled_position`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L133) | [01](../../stories/01-read-in-my-language/STORY.md), [69](../../stories/69-tabs/STORY.md), [104](../../stories/104-image/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Assigned story routes keep the catalog focus and scrolled position. **I** bounds or layout, host effect or error data |
| [`reveal_tab_focus_scrolls_fourteen_named_fields_in_both_directions`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L197) | [62](../../stories/62-reveal-tab-focus/STORY.md) | Both | **A** Reveal tab focus scrolls fourteen named fields in both directions |
| [`workspace_narrow_moves_the_same_named_tab_without_an_extra_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L228) | [69](../../stories/69-tabs/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Workspace narrow moves the same named tab without an extra selection. **I** bounds or layout |
| [`chart_preview_keeps_its_accessible_guides_after_namespacing`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L254) | [102](../../stories/102-chart/STORY.md) | Both | **A** Chart preview keeps its accessible guides after namespacing |
| [`components_back_restores_the_scrolled_image_arrow_and_filter`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L272) | [104](../../stories/104-image/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Components back restores the scrolled image arrow and filter. **I** bounds or layout, host effect or error data |
| [`image_detail_browses_past_an_unavailable_second_image`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L313) | [104](../../stories/104-image/STORY.md) | Both | **A** Image detail browses past an unavailable second image. **I** paint or image data |
| [`tabs_preview_shows_two_interactive_choices_in_one_row`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L349) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs preview shows two interactive choices in one row. **I** bounds or layout |
| [`language_story_previews_show_the_outcome_specific_examples`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L372) | [01](../../stories/01-read-in-my-language/STORY.md) | Both | **A** Language story previews show the outcome specific examples |
| [`media_samples_fit_their_native_roles_and_story_layout`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L393) | [77](../../stories/77-attachment/STORY.md), [82](../../stories/82-message/STORY.md), [83](../../stories/83-message-scroller/STORY.md), [104](../../stories/104-image/STORY.md) | Both | **A** Media samples fit their native roles and story layout. **I** bounds or layout, paint or image data |
| [`story_review_quantity_cards_match_the_form_and_accepted_limits`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L428) | [31](../../stories/31-number-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Story review quantity cards match the form and accepted limits |
| [`story_review_return_label_tracks_the_language_and_restores_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L458) | [01](../../stories/01-read-in-my-language/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Story review return label tracks the language and restores focus. **I** bounds or layout |

## settings_forms

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`forms_select_all_keeps_its_draft_across_the_preview_and_detail`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L9) | [28](../../stories/28-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Forms select all keeps its draft across the preview and detail |
| [`settings_command_empty_results_keep_the_measured_height_and_return_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L44) | [17](../../stories/17-command/STORY.md), [26](../../stories/26-settings/STORY.md) | Both | **A** Settings command empty results keep the measured height and return focus. **I** bounds or layout |
| [`panel_button_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L114) | [02](../../stories/02-button/STORY.md) | Both | **A** Save starts once despite a second click. Finish ends the save |
| [`panel_checkbox_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L135) | [07](../../stories/07-checkbox/STORY.md) | Both | **A** Select one option, select all, then reset to zero |
| [`panel_switch_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L148) | [10](../../stories/10-switch/STORY.md) | Both | **A** One switch changes. The locked switch leaves the accepted count at one |
| [`panel_radio_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L162) | [08](../../stories/08-radio/STORY.md) | Both | **A** Express stays selected after a click on locked Pickup |
| [`panel_settings_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L172) | [26](../../stories/26-settings/STORY.md) | Both | **A** Auto Update turns on. Reset turns it off |
| [`panel_slider_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L191) | [11](../../stories/11-slider/STORY.md) | Both | **A** The Right key increases the logarithmic value above ten |
| [`panel_toggle_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L210) | [05](../../stories/05-toggle/STORY.md) | Both | **A** Week replaces Day. Bold and Italic stay selected together |
| [`panel_toolbar_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L224) | [24](../../stories/24-toolbar/STORY.md) | Both | **A** Bold becomes active. A keyboard-opened menu selects the serif font |
| [`panel_combobox_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L241) | [16](../../stories/16-combobox/STORY.md) | Both | **A** Filter for broccoli and exclude carrot. The click leaves the field without a committed value. **I** bounds or layout |
| [`panel_select_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L254) | [15](../../stories/15-select/STORY.md) | Both | **A** Filter for Pear and confirm the Pear value |
| [`panel_dropdown_button_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L265) | [04](../../stories/04-dropdown-button/STORY.md) | Both | **A** The primary action uses the default export. The nested Report action changes the result |
| [`panel_menu_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L278) | [19](../../stories/19-menu/STORY.md) | Both | **A** Select Search and read its result |
| [`panel_native_menu_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L288) | [23](../../stories/23-native-menu/STORY.md) | Both | **A** The locked item does not run. The nested Report item reports an export |
| [`panel_kbd_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L301) | [18](../../stories/18-kbd/STORY.md) | Both | **A** Read the Plus and Minus endings and an accepted Escape form |
| [`panel_calendar_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L317) | [37](../../stories/37-calendar/STORY.md) | Both | **A** March first stays selected after a click on March second |
| [`panel_date_picker_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L331) | [38](../../stories/38-date-picker/STORY.md) | Both | **A** A partial range cannot confirm. The complete range crosses into March |
| [`panel_color_picker_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L344) | [40](../../stories/40-color-picker/STORY.md) | Both | **A** Hover preserves the original color. A click commits the red accent |
| [`panel_form_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L362) | [35](../../stories/35-form/STORY.md) | Both | **A** Changing label display preserves the email, biography, and birthday drafts |
| [`panel_input_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L380) | [28](../../stories/28-input/STORY.md) | Both | **A** The same phone edit supplies raw digits and a formatted number |
| [`panel_number_input_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L390) | [31](../../stories/31-number-input/STORY.md) | Both | **A** Repeated increase stops at ten |
| [`panel_otp_input_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L404) | [32](../../stories/32-otp-input/STORY.md) | Both | **A** Read six entered digits. Typing after a locked-field click leaves the count unchanged |
| [`panel_questionnaire_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L416) | [36](../../stories/36-questionnaire/STORY.md) | Both | **A** Report missing detail. Enter detail and read the submitted result |
| [`panel_rating_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L435) | [12](../../stories/12-rating/STORY.md) | Both | **A** Select four stars. A click on a locked group leaves its three-star value |
| [`panel_speech_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L446) | [42](../../stories/42-speech/STORY.md) | Both | **A** Cancel the sample and find no transcript. **I** bounds or layout |
| [`panel_stepper_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L456) | [13](../../stories/13-stepper/STORY.md) | Both | **A** Changing the axis keeps the second step selected |
| [`panel_textarea_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L466) | [29](../../stories/29-textarea/STORY.md) | Both | **A** Chat count updates independently. The Notes draft survives Back |
| [`panel_time_field_demonstrates_its_outcome`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L482) | [39](../../stories/39-time-field/STORY.md) | Both | **A** The Up key changes the appointment seconds. It leaves the locked seconds at zero |
| [`settings_and_forms_workflows_retain_their_six_cases_and_results`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L498) | [10](../../stories/10-switch/STORY.md), [31](../../stories/31-number-input/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Check three preference and three quantity workflows. Correct invalid quantity and preserve customer name |
| [`catalog_section_tabs_use_arrows_and_manual_activation`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L557) | [69](../../stories/69-tabs/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Catalog section tabs use arrows and manual activation |
| [`checkbox_related_story_preserves_mixed_state_and_returns_to_its_card`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L582) | [07](../../stories/07-checkbox/STORY.md), [108](../../stories/108-shell/STORY.md) | Both | **A** Checkbox related story preserves mixed state and returns to its card. **I** rendered accessibility attributes |
| [`settings_and_forms_details_use_readable_fields_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L624) | [26](../../stories/26-settings/STORY.md), [35](../../stories/35-form/STORY.md) | Both | **A** Settings and forms details use readable fields. **I** bounds or layout |
| [`calendar_travel_preview_retains_the_latest_detail_date`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L674) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar travel preview retains the latest detail date |
| [`calendar_month_navigation_keeps_the_selected_date`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L713) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation keeps the selected date. **I** bounds or layout |
| [`calendar_month_navigation_pickers_keep_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L737) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation pickers keep selection. **I** bounds or layout |
| [`calendar_month_navigation_keeps_reference_examples_independent`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L792) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar month navigation keeps reference examples independent. **I** bounds or layout |
| [`calendar_shows_four_ordered_examples_inline`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L830) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar shows four ordered examples inline. **I** bounds or layout |
| [`calendar_single_month_selects_dates_with_keyboard_and_pointer`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L877) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar single month selects dates with keyboard and pointer. **I** bounds or layout |
| [`calendar_multiple_months_scrolls_horizontally_and_keeps_one_date`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L910) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar multiple months scrolls horizontally and keeps one date. **I** bounds or layout, host effect or error data |
| [`calendar_disabled_matcher_blocks_recurring_weekdays`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L991) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar disabled matcher blocks recurring weekdays. **I** rendered accessibility attributes |
| [`calendar_detail_scrolls_to_the_last_date_in_a_narrow_window`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1049) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar detail scrolls to the last date in a narrow window. **I** bounds or layout |
| [`calendar_detail_aligns_weekday_columns_in_two_months`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1087) | [37](../../stories/37-calendar/STORY.md) | Both | **A** Calendar detail aligns weekday columns in two months |
| [`catalog_categories_remain_independent_between_sections`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1115) | [108](../../stories/108-shell/STORY.md) | Both | **A** Catalog categories remain independent between sections. **I** bounds or layout |

## sidebar_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`sidebar_nested_selection_survives_collapse_preview_and_return`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L82) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar nested selection survives collapse preview and return. **I** bounds or layout |
| [`sidebar_placement_and_modes_keep_the_active_route_reachable`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L114) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar placement and modes keep the active route reachable. **I** bounds or layout |
| [`sidebar_platform_routes_and_locked_items`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L155) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar platform routes and locked items |
| [`sidebar_dynamic_children_and_switch_keep_independent_state`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L220) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar dynamic children and switch keep independent state. **I** bounds or layout, rendered accessibility attributes |
| [`sidebar_project_prompt_creates_one_named_route`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L247) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar project prompt creates one named route. **I** bounds or layout |
| [`sidebar_workspace_summary_and_company_choices`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L268) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar workspace summary and company choices |
| [`sidebar_disclosure_is_independent_of_selection_until_click_to_open`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L295) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar disclosure is independent of selection until click to open. **I** bounds or layout |
| [`sidebar_context_commands_keep_the_route`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L321) | [65](../../stories/65-sidebar/STORY.md), [10](../../stories/10-switch/STORY.md) | Both | **A** Sidebar context commands keep the route. **I** bounds or layout |

## slider_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`default_and_range_respect_steps_and_coincident_endpoints`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L56) | [11](../../stories/11-slider/STORY.md) | Both | **A** Default and range respect steps and coincident endpoints |
| [`reversed_capacity_duration_and_temperature_keep_separate_values`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L85) | [11](../../stories/11-slider/STORY.md) | Both | **A** Reversed capacity duration and temperature keep separate values |
| [`speed_and_output_map_track_positions_and_boundaries`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L113) | [11](../../stories/11-slider/STORY.md) | Both | **A** Speed and output map track positions and boundaries |
| [`color_channels_are_vertical_and_copy_the_latest_color`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L140) | [11](../../stories/11-slider/STORY.md) | Both | **A** Color channels are vertical and copy the latest color. **I** bounds or layout, host effect or error data |
| [`options_lock_all_channels_without_changing_their_values`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L177) | [11](../../stories/11-slider/STORY.md) | Both | **A** Options lock all channels without changing their values. **I** rendered accessibility attributes |
| [`speed_preview_and_detail_share_the_same_value`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L236) | [11](../../stories/11-slider/STORY.md) | Both | **A** Speed preview and detail share the same value |

## stepper_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`stepper_groups_keep_independent_choices_across_orientation_and_disabled_input`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L62) | [13](../../stories/13-stepper/STORY.md) | Both | **A** Stepper groups keep independent choices across orientation and disabled input. **I** bounds or layout |
| [`stepper_sizes_keep_the_current_step_at_both_widths`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L120) | [13](../../stories/13-stepper/STORY.md) | Both | **A** Stepper sizes keep the current step |

## switch_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`each_setting_changes_once_and_keeps_keyboard_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L75) | [10](../../stories/10-switch/STORY.md) | Both | **A** Each setting changes once and keeps keyboard focus. **I** bounds or layout, rendered accessibility attributes |
| [`locked_on_and_off_switches_ignore_pointer_and_keyboard`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L118) | [10](../../stories/10-switch/STORY.md) | Both | **A** Locked on and off switches ignore pointer and keyboard. **I** rendered accessibility attributes |
| [`size_changes_keep_long_tracks_and_semantic_colors`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L164) | [10](../../stories/10-switch/STORY.md) | Both | **A** Size changes keep long tracks and semantic colors. **I** paint or image data |
| [`preview_changes_reach_detail_and_reset_restores_defaults`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L208) | [10](../../stories/10-switch/STORY.md) | Both | **A** Preview changes reach detail and reset restores defaults |

## tabs_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`tabs_rows_support_pointer_keyboard_and_disabled_choices`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L67) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs rows support pointer keyboard and disabled choices. **I** rendered accessibility attributes |
| [`tabs_more_keeps_one_selection_and_restores_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L114) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs more keeps one selection and restores focus. **I** bounds or layout, rendered accessibility attributes |
| [`tabs_editing_preserves_identity_and_handles_the_last_tab`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L157) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs editing preserves identity and handles the last tab. **I** bounds or layout |
| [`tabs_size_and_width_change_layout_without_losing_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L190) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs size and width change layout without losing selection. **I** bounds or layout |
| [`tabs_drag_reorders_only_siblings_and_keeps_the_selected_document`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L329) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs drag reorders only siblings and keeps the selected document. **I** host effect or error data |
| [`tabs_context_commands_use_the_invoked_tab`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L371) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs context commands use the invoked tab. **I** bounds or layout |
| [`tabs_strip_icons_do_not_create_independent_actions`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L398) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs strip icons do not create independent actions. **I** bounds or layout |
| [`tabs_static_examples_share_an_index_but_dynamic_choices_stay_independent`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L430) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs static examples share an index but dynamic choices stay independent |
| [`tabs_more_menu_lists_every_choice_for_six_strips_only`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L464) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs more menu lists every choice for six strips only. **I** bounds or layout |
| [`tabs_dynamic_add_scrolls_the_segmented_strip_to_the_new_tab`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L531) | [69](../../stories/69-tabs/STORY.md) | Both | **A** Tabs dynamic add scrolls the segmented strip to the new tab. **I** bounds or layout |

## toggle_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`single_choices_replace_and_clear_within_their_group`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L69) | [05](../../stories/05-toggle/STORY.md), [06](../../stories/06-toggle-group/STORY.md) | Both | **A** Single choices replace and clear within their group |
| [`formatting_and_icon_groups_keep_independent_pressed_values`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L102) | [05](../../stories/05-toggle/STORY.md), [06](../../stories/06-toggle-group/STORY.md) | Both | **A** Formatting and icon groups keep independent pressed values |
| [`preview_and_size_changes_survive_navigation_until_reset`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L146) | [05](../../stories/05-toggle/STORY.md), [06](../../stories/06-toggle-group/STORY.md) | Both | **A** Preview and size changes survive navigation until reset |

## tree_review

| Test | Story | Mode | Assertion groups |
| --- | --- | --- | --- |
| [`file_tree_commands_target_the_selected_file_and_dismiss_in_both_modes`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L29) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree commands target the selected file and dismiss. **I** bounds or layout, rendered accessibility attributes |
| [`file_tree_preview_keeps_selection_and_discards_closed_menus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L91) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree preview keeps selection and discards closed menus. **I** bounds or layout, rendered accessibility attributes |
| [`folder_context_follows_focus_and_escape_returns_to_the_folder`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L134) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder context follows focus and escape returns to the folder. **I** bounds or layout |
| [`secondary_click_targets_the_invoked_row_instead_of_the_previous_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L162) | [70](../../stories/70-tree/STORY.md) | Both | **A** Secondary click targets the invoked row instead of the previous selection. **I** bounds or layout, paint or image data |
| [`folder_menu_excludes_open_and_separates_delete`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L211) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder menu excludes open and separates delete. **I** bounds or layout, rendered accessibility attributes |
| [`folder_row_toggles_on_click_and_space_selects_before_enter_rename`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L236) | [70](../../stories/70-tree/STORY.md) | Both | **A** Folder row toggles on click and space selects before enter rename. **I** bounds or layout |
| [`file_tree_appearance_tracks_focus_depth_and_selected_path`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L284) | [70](../../stories/70-tree/STORY.md) | Both | **A** File tree appearance tracks focus depth and selected path. **I** bounds or layout, paint or image data |
| [`select_item_replays_root_choices_and_skips_an_empty_tree`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L355) | [70](../../stories/70-tree/STORY.md) | Both | **A** Select item replays root choices and skips an empty tree |
| [`tree_copy_arrows_accept_or_cancel_and_return_focus`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L369) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree copy arrows accept or cancel and return focus. **I** bounds or layout |
| [`tree_commands_count_each_accepted_activation_once`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L415) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree commands count each accepted activation once. **I** bounds or layout |
| [`tree_back_closes_transient_menus_and_keeps_selection`](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L453) | [70](../../stories/70-tree/STORY.md) | Both | **A** Tree back closes transient menus and keeps selection. **I** bounds or layout |
