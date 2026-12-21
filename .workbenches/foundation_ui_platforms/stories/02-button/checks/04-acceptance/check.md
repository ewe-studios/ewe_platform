# Button gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/10-button.jpg)
- [View 2](../../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Dark appearance · 10-button](../../../../design/explorer-review/reference/dark/10-button.jpg)

[Section measurements and visual checks](visuals.md)

Run the Button desktop scenarios in Local and signed Server modes. Compare each example in the gallery feature.
Record failures separately from the visual checks.

## Executable coverage

Run the desktop checks from the repository root. Each delivery mode starts with a new gallery.
The signed session checks the controls inside the Button detail. The catalogue keeps its application preview hidden behind this view.

```sh
cargo test -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- button:: button_integration:: button_variants_integration:: simulated_button_variants::
cargo test -p component_explorer --features desktop-headless-acceptance --test integration -- button
```

The preview tests scroll to Save, check that it starts one operation and verify that Finish restores Save.
The signed test checks that Size persists when Loading changes. It excludes both preview actions from the detail.

The `variants_fit_the_panel_at_both_review_widths` check compares all 12 frame positions and sizes at 1141 × 1399.
It adds 961 pixels to each position from the continuation image.
It also checks the 1320 and 640 pixel layouts for overflow.
The `alternate_theme` check compares the six symbol colors, four progress rings, outlines and custom pointer states after a theme switch.

Numbers follow the order in [gallery cases](../../features/03-story.md#scenarios).

| Cases | Executable examples |
| --- | --- |
| 1, 21, 28 | `toolbar`, `complete_story_in_kit_order`, `groups` |
| 2, 23, 25 | `ordered_faces_and_unlabelled_symbols`, `icon_row` |
| 3 | `progress_matches_four_labels_and_sweeps`, `progress_shows_each_percentage` |
| 4, 22 | `holding_preserves_the_label_and_target`, `release_keeps_the_story_without_a_receipt` |
| 5, 6, 29 | `disabled`, `loading` |
| 7 | `press_shadow` |
| 8–10 | `keyboard_selection` |
| 11 | `disable_during_loading` |
| 27 | `heart` |
| 12, 14 | `selected_and_shadow` |
| 13, 31 | `compact` |
| 15, 16, 32 | `exact_section_copy_and_actions`, `reference_rows`, `outline_colors`, `ordered_faces_and_unlabelled_symbols` |
| 17, 18, 19 | `groups`, `single`, `multiple` |
| 20 | `custom_row_geometry` |
| 20, 26 | `custom_color`, `sizes`, `ordered_faces_and_unlabelled_symbols` |
| 24 | `caret` |
| 30 | `page_description_matches_kit`, `exact_section_copy_and_actions` |
| 33–36 | `sizes`, `each_size_choice_selects_only_its_size_at_both_widths` |
| 37–40 | `custom_pointer_states` |
| 41–44 | `custom_disabled_fill` |
| 45–48 | `custom_loading_fill` |
| 49–54 | `enabled_button_without_visible_text`, `accessible_button_at_rest`, `symbol_paint_bounds`, `symbol_stroke_and_contours`, `painted_face`, `medium_square_gap_and_symbol` |
| 55–60 | `rotating_loading_symbol`, `loading_replaces_then_restores_symbol` |
| 61–66 | `loading_replaces_then_restores_symbol` |

Run `button::variants::icon_only::` in both modes. Each position has its own cases.
The modules follow the row order. They are `primary_search`, `info`, `danger_close`, `second_primary_search`, `outline_search` and `ghost_arrow_left`.
Cases 33–36 also use `xsmall_square_and_symbol`, `small_square_and_symbol`, `medium_square_gap_and_symbol` and `large_square_and_symbol`.
Compare the [icon measurements and manual steps](visuals.md#icon-only-proportions-and-states).

Target Outline Button. Compare the other two buttons before and after each pointer action.
The driver records the resting fill and each result after entry, press, release and exit. Follow the [manual comparison](visuals.md#custom-color-pointer-comparison) for final rendering.

Case 30 checks the page description separately. A wrong description does not stop the section, toolbar, geometry or action checks.

The held and released checks measure label, geometry and route.
The `press_shadow` check measures both shadow layers before, during and after a press.
It repeats the press during loading and checks that Shadow can hide both layers.
The drawing checks measure each progress arc and its painted color.
The symbol checks compare each delivered file with the Kit artwork.
They check the painted symbol center, tint and rotation separately.
Compare the rendered shapes with the images.
The `custom_loading_fill` check measures the 20% resting fill and the 80% spinner opacity.
The renderer applies 80% to the full button. Its painted fill therefore has 16% opacity.
The host reports invocation. It cannot count Kit console events or prove that an unchanged screen received a pointer callback.
