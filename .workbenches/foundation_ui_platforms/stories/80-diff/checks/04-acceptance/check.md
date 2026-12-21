# Diff gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs)

Compare the full page with each Kit image. Select the remaining examples from the menu.

- [View 1](../../../../design/explorer-review/reference/light/24-diff.jpg)

[Section measurements and visual checks](visuals.md)

Run all 84 cases separately in Local and signed Server modes. Record each result and any missing observation.
Choose each example from Options and Example. Scrolling only moves within the current patch.

## Executable coverage

Use the Diff scenarios (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/diff/spec.rs`) and desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_diff.rs`).
The numbers below follow the order in [gallery cases](../../features/03-story.md#scenarios). Each test starts with a fresh desktop.
Several tests exercise a sequence of related cases. A failure can prevent later steps from running.
Record those steps as unverified.

| Cases | Tests |
| --- | --- |
| 83 | `page_title_and_description` |
| 1, 2, 44 | `opening_labels`, `opening_layout`, `opening_patch_geometry`, `navigation_icons_and_names`, `retry_patch_shows_the_old_and_new_lines_and_review`, `description_change` |
| 1, 48 | `search_prompt_returns_after_clear`, `empty_search_in_each_theme` and the [manual prompt comparison](visuals.md#search-before-input-and-after-clearing) |
| 2, 3, 39 | `source_marker_colors`, `inline_review_geometry` and the [marker comparison](visuals.md#source-markers) and [review comparison](visuals.md#inline-review) |
| 3, 4, 7, 29, 30, 32, 33 | `next_selects_the_delay_change`, `previous_returns_to_the_attempt_count`, `description_change`, `navigation_wraps_at_scroll_limits` |
| 5, 6, 9 | `split_keeps_the_current_change`, `copying_selected_lines_omits_gutter_numbers`, `horizontal_scroll_and_mode_reset` |
| 8, 38–42 | `resolve_and_reopen`, `warning_details`, `single_line_review`, `review_range` |
| 10, 46–48 | `search_matches_only_source` |
| 11, 43 | `example_menu`, `display_defaults` |
| 12, 13, 66 | `an_unchanged_file_disables_change_navigation` |
| 14, 15, 67, 68, 75 | `added_and_deleted_columns` |
| 16, 54 | `unicode_is_lossless` |
| 17, 55, 56 | `long_lines_wrap_without_edits`, `horizontal_scroll_and_mode_reset` |
| 18, 24, 25, 57, 59 | `indicators_and_tint` |
| 19, 60 | `hover_follows_pointer` |
| 20, 21, 74 | `inline_emphasis`, `words_rebuilds_in_split` |
| 22, 23, 45, 58 | `separators` |
| 26–28, 49, 50, 79–82 | `large_file_context`, `keyboard_paging` |
| 34–37 | `pull_request_files_and_disclosure` |
| 51, 52 | `metadata_only` |
| 53 | `missing_newline` |
| 61–65 | `conflict_choices` |
| 69–73, 84 | `fold_edges` |
| 76–78 | `keyboard_selection`, `select_all_added_source` |

Case 31 uses `next_after_description_uses_the_scroll_limit`. Check the alternate branch manually if the frame only permits one outcome.
If the last row already fits, verify wrapping instead. Record the viewport and last visible row.
The [visual checklist](visuals.md) lists the observations that require separate comparison.
A failed lookup of a control or asset leaves the associated behavior unverified.
