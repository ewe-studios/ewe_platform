# Image gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs)

Run all five examples in Local and signed Server modes. Start each manual example with its stated setup.
The four existing tests cover these examples. Record the two resize results separately.

| Gallery example | Existing test | Observation |
| --- | --- | --- |
| Open Image | `open_image` | Check the page and single remote image after the click. |
| Narrow the Image window | `resize_the_window`, first resize | Check the initial 1141 × 1399 view. Record the 640 × 760 result before widening. |
| Widen the narrow Image window | `resize_the_window`, second resize | Verify the 640 × 760 setup. Record the 1320 × 1000 result. |
| Compare the visible headings and descriptions | `compare_the_visible_headings_and_descriptions` | Check the two text pairs and their order. |
| Compare the complete artwork | `compare_the_complete_artwork` | Check frame geometry and source. Use the capture comparison for painted details. |

If the narrow view fails, record that failure. Leave widening open until its setup matches.

Compare the [measured page and section](visuals.md). Record a capture, mode, dimensions and differences for each case.
Reject any missing or extra example. Keep visual review open until the capture matches.

- [View 1](../../../../design/explorer-review/reference/light/35-image.jpg)

Run the [painted artwork comparison](visuals.md#compare-the-painted-illustration) with separate captures from both modes.
Record the full accessible label and verify that it belongs to the illustrated symbols.
