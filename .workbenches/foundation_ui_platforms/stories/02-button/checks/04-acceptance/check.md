# Button gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/10-button.jpg)
- [View 2](../../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Dark appearance · 10-button](../../../../design/explorer-review/reference/dark/10-button.jpg)

[Section measurements and visual checks](visuals.md)

Run the Button desktop scenarios in Local and signed Server modes. Compare all 42 examples.
Record failures separately from the visual checks. Product verification remains pending.

## Executable coverage

Use the desktop headless target and filter on `button::`. Each scenario runs in both modes.
Numbers follow the order in [gallery.feature](gallery.feature). Cases 27–30 cover size. Cases 31–42 cover pointer actions.

| Cases | Executable examples |
| --- | --- |
| 1, 16, 22 | `toolbar`, `complete_story_in_kit_order`, `groups` |
| 2, 18, 20 | `ordered_faces_and_unlabelled_symbols`, `icon_row` |
| 3 | `progress_matches_four_labels_and_sweeps`, `progress_shows_each_percentage` |
| 4, 17 | `holding_preserves_the_label_and_target`, `release_keeps_the_story_without_a_receipt` |
| 5, 6, 23 | `disabled`, `loading` |
| 7, 9 | `selected_and_shadow` |
| 8, 25 | `compact` |
| 10, 11, 26 | `exact_section_copy_and_actions`, `reference_rows`, `outline_colors`, `ordered_faces_and_unlabelled_symbols` |
| 12, 13, 14 | `groups`, `single`, `multiple` |
| 15 | `custom_row_geometry` |
| 15, 21 | `custom_color`, `sizes`, `ordered_faces_and_unlabelled_symbols` |
| 19 | `caret` |
| 24 | `page_description_matches_kit`, `exact_section_copy_and_actions` |
| 27–30 | `sizes`, `each_size_choice_selects_only_its_size_at_both_widths` |
| 31–34 | `custom_pointer_states` |
| 35–38 | `custom_disabled_fill` |
| 39–42 | `custom_loading_fill` |

Each pointer case applies to Custom Button, Outline Button and Icon Button.
The driver records the resting fill and each result after entry, press, release and exit. Follow the [manual comparison](visuals.md#custom-color-pointer-comparison) for final rendering.

Case 24 checks the page description separately. A wrong description does not stop the section, toolbar, geometry or action checks.

The held and released checks measure label, geometry and route. Check the shadow visually.
The Shadow option check measures selection independently. Inspect the theme change visually.
The drawing checks compare contour structure, direction and arc sweeps. Compare the rendered shapes with the images.
The host reports invocation. It cannot count Kit console events or prove that an unchanged screen received a pointer callback.
