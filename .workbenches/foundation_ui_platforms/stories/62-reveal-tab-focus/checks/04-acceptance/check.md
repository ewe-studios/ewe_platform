# RevealTabFocus gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs)

Compare the [section measurements](visuals.md) at the original image size. Scroll within the single example.
Run the desktop scenarios (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/reveal_tab_focus/spec.rs`) locally and through the in-process server.
Use a fresh desktop for each case. Check all sixteen examples, the full round trip and clipped Field 8.
Record failures separately from the manual checks listed in the visual comparison.

- [View 1](../../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

## Match examples to desktop cases

| Gallery example | Desktop case |
| --- | --- |
| Open Reveal Tab Focus | `open_nested_form` |
| Press Tab | `tab_into_form` |
| Press Tab within the form | `tab_to_last_inner_field` |
| Press Tab out of the form | `tab_out_of_form` |
| Press Shift and Tab | `back_into_form` |
| Move backward with Shift and Tab | `back_out_of_form` |
| Compare the visible headings and descriptions | `read_headings` |
| Type Draft in Field 10 | `type_and_revisit_draft` before reverse navigation |
| Return to a draft after scrolling away | `type_and_revisit_draft` at each forward stop from Field 5 through Field 10 |
| Inspect the initial scroll position | `initial_position` |
| Scroll only the inner form | `scroll_inside_form` |

For each return example, start with Draft in Field 10. Use Shift+Tab to reach Field 4.
Confirm the inner viewport clips Field 10. Advance to the row's starting field as setup.
Press Tab once. Compare the new focus, complete row and displayed text with that example.
The desktop case checks focus and geometry at each stop. It checks all drafts after the last stop.
Check the intermediate text manually in both modes. Reject a visible prefix or a changed value.
Also run `traverse_both_ways` and `reveal_clipped_previous_field` for the complete route and the clipped reverse stop.
