# Rating gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/56-rating.jpg)

Use the [measured section checks](visuals.md) for all three rows.
Run each of the eleven cases in Local and signed Server modes with fresh state.
Record the mode, size, action, three resulting values and image differences.
Check all five positions in every row. Reject an extra change from hover, resize or Disabled.
The simulated desktop checks icon names, resolved file contents, declared colors and geometry. The native fixture checks values and change counts.
Complete the [painted star comparison](visuals.md#painted-star-comparison) in each mode.
Keep visual review open until both modes have matching evidence.
