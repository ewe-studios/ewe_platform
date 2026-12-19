# ColorPicker gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

[Compare both sections and the toolbar](visuals.md) before testing the popup.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

Run the seventeen desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/color_picker/spec.rs`) in Local and in-process Server modes.
Record signed Server results separately.
Record each mismatch with its mode, control, expected value and observed value.
A missing named control fails the example. Verify the unmeasured details separately.

## Case mapping

The 23 gallery examples map to 17 Rust cases. Each Rust case starts a fresh session in each mode.
Run the four size rows in order in one session. Start at Medium with the three specified colors.
Use each resulting size and all three retained colors as the next starting state. Do not reset between choices.
The hover case checks pointer entry and exit separately. The input driver reads each draft before it sends Enter.
For invalid input, the driver accepts either filtered text or the complete invalid draft before submission.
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
