# Shimmer gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/65-shimmer.jpg)

[Measured layout and source details](visuals.md) · Desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/shimmer/desktop.rs`)

Run all twelve examples in both modes. Record the first mismatch in each case.
Use a tall window to inspect lower sections. Use the original viewport for the image comparison.
The simulated desktop measures named boxes and gradient rectangles. It cannot prove glyph painting or signed network transport.
Check the [open observations](visuals.md#open-observations) separately. Verify the action count with the base check.
A renderer that paints glyphs directly needs a separate observation method for the sweep.
No product result has been recorded.

## Case order

The desktop specification uses the following methods in gallery order.
Each case starts from a fresh page.

| Scenario | Method |
| --- | --- |
| Open Shimmer | `open_shimmer` |
| Observe four seconds | `four_seconds` |
| Compare the bands | `band_widths` |
| Watch both labels | `opposite_directions` |
| Choose Replay | `replay` |
| Narrow the window | `narrow_window` |
| Compare the visible headings and descriptions | `headings` |
| Compare the shared shimmer samples | `shared_style` |
| Choose Replay below the single label | `independent_replay` |
| Read the labels in each group | `ordered_labels` |
| Inspect Typography and wrapping | `typography` |
| Read the loading text with reduced motion | `reduced_motion` |
