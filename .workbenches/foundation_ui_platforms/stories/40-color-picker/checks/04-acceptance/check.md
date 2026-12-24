# ColorPicker gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

[Compare both sections and the toolbar](visuals.md) before testing the popup.

## Desktop checks

Read the [examples](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/color_picker/spec.rs) and [feature map](trace.tsv).
Use the [ColorPicker registrations](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/color_picker/desktop.rs) and the [settings workflow registrations](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/desktop.rs).
Run both sets in Local and in-process Server modes.
Each run starts with a fresh, unfiltered catalog.
The driver brings the card into view and clicks it.
The title check enters `picker` in the sidebar.
It checks both matching titles, chooses ColorPicker and checks the retained query, heading, status and example.

The [shared ColorSelect case](../../../41-color-select/features/03-story.md#scenarios) uses `choose_empty_field_swatch`.
It opens the empty field, saves red, previews blue and reads all four color channels.
Escape preserves the saved red value and the other two fields.

Two settings workflows exercise Theme Color in the open detail page.

- `hovering_red_keeps_the_original_accent_color` checks that Escape cancels the temporary preview.
- `clicking_red_after_hover_commits_the_red_accent_color` reopens the picker to check its saved value.

Record external signed Server results separately.
Record each mismatch with its mode, control, expected value and observed value.
A missing named control fails the example.

## macOS results

All 40 checks passed. Each mode passed 17 ColorPicker cases, one shared ColorSelect case and two settings workflows.
No check was ignored. The in-process Server checks use the application service in a simulated desktop window.
These checks do not cover an external signed Server session.

## Case mapping

The 23 gallery examples map to 17 Rust cases. Each Rust case starts a fresh session in each mode.
Run the four size rows in order in one session. Start at Medium with the three specified colors.
Use each resulting size and all three retained colors as the next starting state. Do not reset between choices.
The hover case checks pointer entry and exit separately. The input driver reads each draft before it sends Enter.
For invalid input, the check accepts either filtered text or the complete invalid draft before submission.
Both paths must preserve the committed red value. Only `read_page_description` compares the page description text.
The reading order check uses its location.

| Gallery scenario | Desktop case |
| --- | --- |
| Open ColorPicker | `open_color_picker` |
| Choose a different swatch | `choose_theme_swatch` |
| Click the text area of Color Select | `click_field_text` |
| Reopen the first field from its caret | `reopen_from_caret` |
| Choose a different form color | `choose_form_swatch` |
| Change the size from Medium to Large | `resize_controls` |
| Change the size from Large to Small | `resize_controls` |
| Change the size from Small to XSmall | `resize_controls` |
| Change the size from XSmall to Medium | `resize_controls` |
| Read the page description | `read_page_description` |
| Compare the visible headings and section descriptions | `read_headings` |
| Check the reading order | `check_reading_order` |
| Measure the section frames | `measure_section_frames` |
| Inspect the second Color Select | `inspect_blank_field` |
| Open the blank Color Select | `open_blank_field` |
| Switch the blank picker to HSLA | `switch_blank_to_hsla` |
| Hover over a red swatch | `hover_red` |
| Leave the red swatch | `hover_red` |
| Dismiss the preview with Escape | `dismiss_red` |
| Edit the red preview | `commit_hex` |
| Commit #FF0000 | `commit_hex` |
| Attempt an invalid hexadecimal edit | `reject_invalid_hex` |
| Submit #GG0000 | `reject_invalid_hex` |

See the [native image comparison](native/comparison.md) for the initial light page in both modes.
