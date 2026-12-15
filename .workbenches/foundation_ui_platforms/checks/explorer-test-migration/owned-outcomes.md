# Owned Explorer outcome check migration

[Issue 2510][issue] tracks the five [original desktop tests][original].
The [Explorer plan][plan] gives Share as an explicit migration example.
The panel table links the numbered gallery feature for each original panel.
The [Dialog gallery feature][story-79] records its Kit example. The Share sample and its text come from the Explorer plan and original test.
The earlier inventory links category navigation to the [Shell story][shell]. That story describes price boards. The original Explorer test supplies the category example.

The [shared specification][spec] names 75 cases. The [desktop registration][registration] creates a fresh fixture per case and delivery mode.
The [driver][driver] runs 71 action-frame cases and four simulated desktop keyboard cases in each mode.
The 142 frame registrations inspect named nodes, text, labels and enabled state after applying an action frame.
The eight simulated desktop registrations check Detail Share through Enter and Escape.
Each named When sends one action. Earlier actions and their observations run in Given.
The [integration checks][integration] run four frame replays and one simulated desktop geometry check in both delivery modes.

## Action and renderer evidence

| Original lines | Original path | Replacement |
| --- | --- | --- |
| [19–75][old-frame] | Open the named catalog route. Find the current named action. Trigger it, decode its reply and apply the frame. | The frame driver reuses the catalog setup and checks every action lookup, reply, decode and application. |
| [77–109][old-observe] | Inspect current nodes for visibility, text, accessible labels, classes and enabled state. | Shared assertions read those observations through the driver. Integration checks inspect the exact classes and the Share subtree. |
| [508–519][old-panels] | Use one catalog per mode. Enter each of 28 panels, replay all original actions, and return with Back. | `replay_the_frame_sequence_for_all_twenty_eight_panels` keeps the session, action order and count assertion. |
| [521–533][old-workflows] | Use one catalog per mode. Open Stories, enter each of nine stories, replay their actions, and return to Stories. | `replay_the_frame_sequence_for_all_nine_workflows` keeps the session, action order and count assertion. |
| [535–560][old-category] | Open Stories and choose Collections. Visit the long collection and return. Choose All. | `replay_the_story_category_frames_after_returning_from_a_story` keeps each of those action frames. The shared category cases check the card observations below. |
| [562–575][old-gallery] | Select the gallery Share opener, then Cancel. | `replay_the_gallery_share_open_and_cancel_frames` keeps both action frames. The shared gallery cases check size and dismissal. |
| [580–614][old-wide-share] | Enter Dialog. Enter the Share opener. Measure the body, note, file and three buttons. | `detail_share_has_the_expected_geometry_at_both_window_sizes` checks both Enter results and all six lookups. The note is at least 360 points wide. The file is above the note. The three buttons are at least 44 points high. The Share action is right of the dialog center and Cancel. |
| [615–621][old-compact-share] | Resize the same window to 640 by 720 points. Measure the narrow note. | The same integration test checks the note lookup, a minimum width of 300 points, and both horizontal viewport limits. |
| [622–627][old-close-share] | Close Share by keyboard in the narrow window. The dialog is absent and the opener has focus. | Shared `closing_detail_share_hides_it_and_returns_focus` sends Enter through the simulated desktop and reads dialog visibility and focus. |
| [628–636][old-escape-share] | Reopen Share. Enter Access and Can edit. Press Escape. The dialog is absent and the opener has focus. | Shared `escape_closes_detail_share_and_returns_focus` uses the same setup and Escape binding. |
| [637–641][old-reopen-share] | Reopen Share after Escape. Access reads “Can view”. | Shared `reopening_after_escape_discards_the_access_edit` checks the actual text in the new dialog. |

Gallery Share frame checks read the file-size node and check that Cancel removes the dialog body node.
The Detail Share frame sequence shows that reopening after Cancel discards the access edit.
The simulated desktop Detail Share checks read the opener focus after Cancel, Close and Escape.
They also check dialog dismissal and the access value after reopening following Escape.

## Panel observations

Each row names the original line and the replacement case. Integration rows retain the exact class tokens from the original.
In the frame cases, the observations describe named nodes and their properties in the current tree.

| Panel and feature | Original line | Expected result | Replacement |
| --- | --- | --- | --- |
| DataTable ([68][story-68], [source][source-DataTable]) | 132 | `data-table-selection` reads “Selected: Notes”. | Shared `loading_more_files_keeps_notes_selected_and_reveals_guide` |
|  | 133 | `data-table-select-guide` appears. | Shared `loading_more_files_keeps_notes_selected_and_reveals_guide` |
|  | 135 | `data-table-selection` reads “No selected row”. | Shared `resetting_the_file_table_clears_its_selection` |
| Empty ([92][story-92], [source][source-Empty]) | 141 | The accessible label for `empty-message` is “No saved files”. | Shared `opening_empty_shows_the_no_saved_files_label` |
|  | 143 | `empty-current-file` reads “Project brief.pdf”. | Shared `adding_a_file_displays_the_project_brief` |
|  | 145 | `empty-message` appears. | Shared `resetting_the_file_example_restores_the_empty_message` |
| List ([59][story-59], [source][source-List]) | 152 | `list-item-50` appears. | Shared `jumping_to_item_fifty_shows_and_selects_it` |
|  | 153 | `list-current` reads “Selected: Item 50”. | Shared `jumping_to_item_fifty_shows_and_selects_it` |
|  | 155 | `list-current` reads “No selected row”. | Shared `resetting_the_list_clears_its_selection` |
| Pagination ([14][story-14], [source][source-Pagination]) | 162 | `pagination-current` reads “Page 2 of 50”. | Shared `next_shows_page_two_and_keeps_locked_next_disabled` |
|  | 163 | `pagination-locked-next` is disabled. | Shared `next_shows_page_two_and_keeps_locked_next_disabled` |
|  | 165 | `pagination-current` reads “Page 1 of 50”. | Shared `resetting_pagination_returns_to_page_one` |
| Scrollbar ([63][story-63], [source][source-Scrollbar]) | 172 | `scrollbar-side` reads “Top and left”. | Shared `changing_scrollbar_sides_reports_top_and_left` |
|  | 174 | `scrollbar-side` reads “Bottom and right”. | Shared `reset_restores_scrollbars_to_bottom_and_right` |
| Table ([67][story-67], [source][source-Table]) | 181 | `table-header-shared` reads “Status”. | Shared `changing_table_style_preserves_the_status_heading` |
|  | 182 | `table-style` reads “Bordered”. | Shared `changing_table_style_preserves_the_status_heading` |
|  | 184 | `table-style` reads “Plain”. | Shared `resetting_the_invoice_table_restores_plain_style` |
| Tree ([70][story-70], [source][source-Tree]) | 192 | `tree-current` reads “Selected: Project brief.pdf”. | Shared `selecting_the_brief_reports_the_selected_file` |
|  | 194 | `tree-select-brief` is absent. | Shared `resetting_the_tree_hides_the_brief` |
| VirtualList ([60][story-60], [source][source-VirtualList]) | 201 | `virtual-list-row-50` appears. | Shared `restoring_the_virtual_list_shows_row_fifty` |
|  | 203 | `virtual-list-current` reads “Selected: Row 51”. | Shared `next_from_the_restored_virtual_list_selects_row_fifty_one` |
|  | 205 | `virtual-list-current` reads “No selected row”. | Shared `resetting_the_virtual_list_clears_its_selection` |
| Alert ([75][story-75], [source][source-Alert]) | 212 | `alert-warning` is absent. | Shared `dismissing_the_warning_removes_it` |
|  | 214 | `alert-warning` appears. | Shared `resetting_the_alert_restores_the_warning` |
| AlertDialog ([76][story-76], [source][source-AlertDialog]) | 222 | `alert-dialog-modal` appears. | Shared `confirmation_keeps_the_alert_dialog_open` |
|  | 224 | `alert-dialog-modal` is absent. | Shared `cancelling_the_alert_dialog_closes_it` |
| Dialog ([79][story-79], [source][source-Dialog]) | 232 | `dialog-share-file-size` reads “2.4 MB”. | Shared `opening_detail_share_shows_file_size_recipient_and_device_notice` |
|  | 233 | `dialog-share-recipient` reads “Maya Chen”. | Shared `opening_detail_share_shows_file_size_recipient_and_device_notice` |
|  | 234 | `dialog-share-notice` reads “This demo keeps the file on this device.”. | Shared `opening_detail_share_shows_file_size_recipient_and_device_notice` |
|  | 238 | The accessible label for `dialog-share-close` is “Close dialog”. | Shared `opening_detail_share_shows_file_size_recipient_and_device_notice` |
|  | 239 | The class list for `dialog-share-note` contains `explorer-share-note`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 241 | `dialog-share-body` is absent. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 247 | `dialog-share-access` reads “Can view”. | Shared `reopening_detail_share_after_cancel_discards_the_access_edit` |
|  | 251 | `dialog-share-confirmed` appears. | Shared `confirming_detail_share_shows_confirmation` |
|  | 253 | `dialog-share-confirmed` is absent. | Shared `resetting_detail_share_removes_confirmation` |
| HoverCard ([81][story-81], [source][source-HoverCard]) | 260 | `hover-card-detail-14` appears. | Shared `opening_the_hover_card_shows_detail_fourteen` |
|  | 262 | `hover-card-details` is absent. | Shared `resetting_the_hover_card_hides_its_details` |
| Notification ([84][story-84], [source][source-Notification]) | 271 | The class list for `notification-task-one` contains `live-region-polite`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 272 | `notification-task-two` appears. | Shared `reporting_the_second_task_shows_its_notice` |
|  | 274 | `notification-task-one` is absent. | Shared `resetting_notifications_removes_the_first_task_notice` |
| Popover ([85][story-85], [source][source-Popover]) | 281 | `popover-form` appears. | Shared `opening_the_popover_shows_the_form` |
|  | 283 | `popover-form` is absent. | Shared `closing_the_popover_hides_the_form` |
| Progress ([86][story-86], [source][source-Progress]) | 291 | `progress-linear` reads “60%”. | Shared `starting_upload_shows_sixty_percent_in_both_displays` |
|  | 292 | `progress-radial` reads “60%”. | Shared `starting_upload_shows_sixty_percent_in_both_displays` |
|  | 294 | `progress-linear` reads “Cancelled”. | Shared `cancelling_upload_reports_cancellation` |
|  | 296 | `progress-radial` reads “Sample upload”. | Shared `resetting_upload_restores_the_sample_label` |
| Sheet ([87][story-87], [source][source-Sheet]) | 303 | The class list for `sheet-end-panel` contains `sheet-end`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 305 | `sheet-end-panel` is absent. | Shared `closing_the_end_sheet_hides_its_panel` |
| Shimmer ([88][story-88], [source][source-Shimmer]) | 313 | The class list for `shimmer-text` contains `shimmer-running`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 315 | The class list for `shimmer-text` contains `shimmer-static`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 317 | The class list for `shimmer-text` contains `shimmer-static`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
| Skeleton ([89][story-89], [source][source-Skeleton]) | 324 | `skeleton-loaded-name` reads “Morgan Lee”. | Shared `loading_the_profile_shows_morgan_lee` |
|  | 326 | `skeleton-loaded-name` is absent. | Shared `resetting_the_profile_removes_the_loaded_name` |
|  | 327 | The class list for `skeleton-slot` contains `skeleton`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
| Spinner ([90][story-90], [source][source-Spinner]) | 334 | The class list for `spinner-status` contains `spinner`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 336 | `spinner-status` is absent. | Shared `finishing_the_task_removes_the_spinner_status` |
| Tooltip ([91][story-91], [source][source-Tooltip]) | 343 | `tooltip-shortcut` appears. | Shared `opening_tooltip_shows_the_shortcut_control` |
|  | 345 | `tooltip-shortcut` is absent. | Shared `removing_the_tooltip_control_hides_it` |
|  | 347 | `tooltip-shortcut` appears. | Shared `resetting_the_tooltip_restores_the_shortcut_control` |
| Attachment ([77][story-77], [source][source-Attachment]) | 356 | `attachment-file` is absent. | Shared `completing_a_retry_after_removal_leaves_the_file_absent` |
|  | 358 | `attachment-file` appears. | Shared `resetting_the_attachment_example_restores_the_file` |
| Bubble ([78][story-78], [source][source-Bubble]) | 365 | `bubble-react` appears. | Shared `reacting_keeps_the_reaction_control_available` |
|  | 367 | `bubble-message` appears. | Shared `resetting_the_bubble_restores_the_message` |
| Clipboard ([46][story-46], [source][source-Clipboard]) | 374 | `clipboard-confirmation` reads “Copied: Project brief.pdf”. | Shared `copying_the_brief_reports_the_copied_file_name` |
|  | 376 | `clipboard-confirmation` reads “Ready to copy”. | Shared `resetting_clipboard_feedback_reports_ready_to_copy` |
| Diff ([80][story-80], [source][source-Diff]) | 383 | The class list for `diff-line-1` contains `diff-current`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 385 | `diff-next` is disabled. | Shared `choosing_an_unchanged_file_disables_next_change` |
|  | 387 | `diff-next` appears. | Shared `resetting_diff_restores_the_next_change_control` |
| EditorDiff ([34][story-34], [source][source-EditorDiff]) | 394 | `editor-diff-gutters-status` reads “Line numbers shown”. | Shared `showing_line_numbers_preserves_the_later_before_revision` |
|  | 395 | `editor-diff-revision-before-12` appears. | Shared `showing_line_numbers_preserves_the_later_before_revision` |
|  | 397 | `editor-diff-gutters-status` reads “Line numbers hidden”. | Shared `resetting_editor_diff_hides_line_numbers` |
| Editor ([33][story-33], [source][source-Editor]) | 404 | The class list for `editor-content` contains `explorer-editor-large`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
|  | 406 | The class list for `editor-content` contains `document-editor`. | Integration `replay_the_frame_sequence_for_all_twenty_eight_panels` |
| Message ([82][story-82], [source][source-Message]) | 413 | `message-transfer` reads “Attachment available”. | Shared `retrying_the_message_attachment_reports_available` |
|  | 415 | `message-transfer` reads “Attachment failed”. | Shared `resetting_the_message_reports_the_attachment_failure` |
| MessageScroller ([83][story-83], [source][source-MessageScroller]) | 423 | `message-scroller-reply` reads “The sample response is ready.”. | Shared `continuing_the_response_shows_the_completed_reply` |
|  | 425 | `message-scroller-conversation` appears. | Shared `resetting_the_response_restores_the_conversation` |

## Story, category and gallery observations

| Example | Original line | Expected result | Replacement |
| --- | --- | --- | --- |
| `collection-long` ([59][story-59], [60][story-60], [source][source-collection-long]) | 437 | `collection-selection` reads “Selected: Row 50”. | Shared `revealing_row_fifty_preserves_its_selection` |
| `collection-empty` ([59][story-59], [92][story-92], [source][source-collection-empty]) | 442 | `collection-empty-message` reads “No rows”. | Shared `opening_the_empty_collection_reports_no_rows` |
| `collection-insert` ([59][story-59], [70][story-70], [source][source-collection-insert]) | 449 | `collection-selection` reads “Selected: Row 50”. | Shared `inserting_a_row_preserves_row_fifty_selection` |
| `interrupt-draft` ([76][story-76], [79][story-79], [source][source-interrupt-draft]) | 457 | `interrupt-dialog` is absent. | Shared `dismissing_the_interruption_keeps_the_draft_and_reports_no_task_result` |
|  | 458 | `interrupt-announcements` reads “Task reports: 0”. | Shared `dismissing_the_interruption_keeps_the_draft_and_reports_no_task_result` |
|  | 459 | `interrupt-draft-input` appears. | Shared `dismissing_the_interruption_keeps_the_draft_and_reports_no_task_result` |
| `interrupt-cancel-task` ([76][story-76], [84][story-84], [source][source-interrupt-cancel-task]) | 467 | `interrupt-status` reads “Task cancelled”. | Shared `cancelling_the_interrupted_task_reports_one_cancellation` |
|  | 468 | `interrupt-announcements` reads “Task reports: 1”. | Shared `cancelling_the_interrupted_task_reports_one_cancellation` |
| `interrupt-announcement` ([76][story-76], [84][story-84], [source][source-interrupt-announcement]) | 476 | `interrupt-status` reads “Task completed”. | Shared `finishing_the_task_reports_once_and_leaves_the_interruption_open` |
|  | 477 | `interrupt-dialog` appears. | Shared `finishing_the_task_reports_once_and_leaves_the_interruption_open` |
|  | 478 | `interrupt-announcements` reads “Task reports: 1”. | Shared `finishing_the_task_reports_once_and_leaves_the_interruption_open` |
| `message-retry` ([77][story-77], [82][story-82], [source][source-message-retry]) | 485 | `message-attachment-status` reads “One file attached”. | Shared `retrying_the_workflow_attachment_completes_one_file` |
|  | 486 | `message-successes` reads “Attachments completed: 1”. | Shared `retrying_the_workflow_attachment_completes_one_file` |
| `message-remove` ([77][story-77], [82][story-82], [source][source-message-remove]) | 493 | `message-attachment-status` reads “No attachment”. | Shared `removing_the_workflow_attachment_reports_no_attachment` |
| `message-held-retry` ([77][story-77], [82][story-82], [source][source-message-held-retry]) | 502 | `message-file-name` is absent. | Shared `completing_the_held_retry_does_not_restore_the_removed_file` |
|  | 503 | `message-successes` reads “Attachments completed: 0”. | Shared `completing_the_held_retry_does_not_restore_the_removed_file` |
| Category ([source][old-category]) | 542 | `story-description-product-updates` reads “Choose whether to receive product updates.”. | Shared `opening_stories_describes_the_product_updates_example` |
|  | 548 | `story-card-collection-long` appears. | Shared `choosing_collections_shows_the_long_collection_and_hides_product_updates` |
|  | 549 | `story-card-product-updates` is absent. | Shared `choosing_collections_shows_the_long_collection_and_hides_product_updates` |
|  | 552 | `story-card-collection-long` appears. | Shared `back_from_the_long_collection_restores_the_category_filter` |
|  | 553 | `story-card-product-updates` is absent. | Shared `back_from_the_long_collection_restores_the_category_filter` |
|  | 556 | `story-card-product-updates` appears. | Shared `choosing_all_categories_restores_the_product_updates_card` |
| Gallery Share ([source][old-gallery]) | 569 | `gallery-dialog-share-file-size` reads “2.4 MB”. | Shared `opening_gallery_share_shows_the_file_size` |
|  | 571 | `gallery-dialog-share-body` is absent. | Shared `cancelling_gallery_share_closes_the_dialog` |

## Controlled wrong observations

Change one captured result per run. Repeat the affected case in both delivery modes.

| Observation | Temporary change |
| --- | --- |
| Frame dispatch | Return an absent reply, invalid frame, or an unresolved action target in separate runs. |
| Shared text | Report “Page 1 of 50” after Next. Report “Can edit” on reopening after dismissal. Report the wrong size for either Share opener. |
| Accessible label | Report “Share file” as the Close label. |
| Named presence | Report the Guide row absent after loading more files. Report the product updates card present after returning to filtered Stories. |
| Enabled state | Report Next in the locked example as enabled after advancing the unlocked example. |
| Keyboard dismissal | Report the Share dialog visible after Cancel, Close, or Escape in separate runs. |
| Keyboard focus | Report focus on an element other than the opener after each keyboard dismissal. |
| Frame structure | Keep the Share body after Close or remove one required class token from a named element. |
| Cardinality | Remove one panel or workflow from the replay inventory. |
| Desktop geometry | Set the note width below its limit, move its right edge outside the compact viewport, or shrink one action below 44 points. |

## Verification and limits

Rust formatting and a standalone test metadata build pass on the Mac. The build uses the compiled desktop dependencies.
The static source audit covers all 101 table observations and all 106 taps listed inside the original arrays.
The integration routes also keep the catalog, panel and story navigation taps around those arrays.
The Share geometry proof retains ten direct comparisons and seven named bounds lookups.
The Mac test build uses the default profile and the assigned Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

The combined Messages, Gallery detail and owned workflow run uses exact test names.
The build adds 142 owned frame checks, 48 simulated desktop outcome checks and 10 integration checks.

| Run | Result | Elapsed test seconds |
| --- | --- | --- |
| Before retirement | All 11 originals and 200 replacements pass. Discovery lists 2,915 tests. | 98.51 |
| Changed observations | All 352 runs fail at their expected assertion lines. | 211.89 |
| After retirement | All 200 replacements pass. Discovery lists 2,904 tests and drops only the 11 originals. | 97.35 |

The runner restores the temporary edits byte for byte before retirement and the final build.
Scoped Rust formatting, Git whitespace and coverage checks for all 118 stories pass.

All five originals, 142 frame registrations, eight simulated desktop outcome registrations and five integration registrations pass.
The changed results produce 230 expected failures.
The shared probes change one captured result per execution. Both modes use the same assertions.
The integration probes detect invalid, missing and unresolved frame inputs.
They also detect changed frame structure, counts and Share geometry.
Signed Server, physical device, browser, Apple mobile, Android, screen reader and Kit visual checks remain open.

The inventory and earlier check records link to the original source revision and the current migration evidence.

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[plan]: ../../plans/component-explorer.md
[shell]: ../../stories/108-shell/STORY.md
[story-14]: ../../stories/14-pagination/features/03-story.md
[story-33]: ../../stories/33-editor/features/03-story.md
[story-34]: ../../stories/34-editor-diff/features/03-story.md
[story-46]: ../../stories/46-clipboard/features/03-story.md
[story-59]: ../../stories/59-list/features/03-story.md
[story-60]: ../../stories/60-virtual-list/features/03-story.md
[story-63]: ../../stories/63-scrollbar/features/03-story.md
[story-67]: ../../stories/67-table/features/03-story.md
[story-68]: ../../stories/68-data-table/features/03-story.md
[story-70]: ../../stories/70-tree/features/03-story.md
[story-75]: ../../stories/75-alert/features/03-story.md
[story-76]: ../../stories/76-alert-dialog/features/03-story.md
[story-77]: ../../stories/77-attachment/features/03-story.md
[story-78]: ../../stories/78-bubble/features/03-story.md
[story-79]: ../../stories/79-dialog/features/03-story.md
[story-80]: ../../stories/80-diff/features/03-story.md
[story-81]: ../../stories/81-hover-card/features/03-story.md
[story-82]: ../../stories/82-message/features/03-story.md
[story-83]: ../../stories/83-message-scroller/features/03-story.md
[story-84]: ../../stories/84-notification/features/03-story.md
[story-85]: ../../stories/85-popover/features/03-story.md
[story-86]: ../../stories/86-progress/features/03-story.md
[story-87]: ../../stories/87-sheet/features/03-story.md
[story-88]: ../../stories/88-shimmer/features/03-story.md
[story-89]: ../../stories/89-skeleton/features/03-story.md
[story-90]: ../../stories/90-spinner/features/03-story.md
[story-91]: ../../stories/91-tooltip/features/03-story.md
[story-92]: ../../stories/92-empty/features/03-story.md
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/owned_outcomes/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/owned_outcomes/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_owned_outcomes.rs
[integration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/owned_outcomes_simulated_desktop.rs
[original]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs
[old-frame]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L19-L75
[old-observe]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L77-L109
[old-panels]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L508-L519
[old-workflows]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L521-L533
[old-category]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L535-L560
[old-gallery]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L562-L575
[old-wide-share]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L580-L614
[old-compact-share]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L615-L621
[old-close-share]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L622-L627
[old-escape-share]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L628-L636
[old-reopen-share]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L637-L641
[source-DataTable]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L129-L135
[source-Empty]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L141-L145
[source-List]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L151-L155
[source-Pagination]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L161-L165
[source-Scrollbar]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L171-L174
[source-Table]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L180-L184
[source-Tree]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L190-L194
[source-VirtualList]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L200-L205
[source-Alert]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L211-L214
[source-AlertDialog]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L220-L225
[source-Dialog]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L231-L253
[source-HoverCard]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L259-L262
[source-Notification]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L268-L274
[source-Popover]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L280-L284
[source-Progress]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L290-L296
[source-Sheet]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L302-L306
[source-Shimmer]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L312-L317
[source-Skeleton]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L323-L327
[source-Spinner]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L333-L337
[source-Tooltip]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L343-L347
[source-Attachment]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L353-L358
[source-Bubble]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L364-L367
[source-Clipboard]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L373-L376
[source-Diff]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L382-L387
[source-EditorDiff]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L393-L397
[source-Editor]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L403-L406
[source-Message]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L412-L415
[source-MessageScroller]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L421-L425
[source-collection-long]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L434-L437
[source-collection-empty]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L442-L442
[source-collection-insert]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L447-L449
[source-interrupt-draft]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L455-L459
[source-interrupt-cancel-task]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L465-L468
[source-interrupt-announcement]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L474-L478
[source-message-retry]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L484-L486
[source-message-remove]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L492-L493
[source-message-held-retry]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L499-L503
