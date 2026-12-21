# Skeleton gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/67-skeleton.jpg)

Use the [measurements and manual checks](visuals.md) for Text and Card.
Run each case in a fresh Local and signed Server session.
Match the five scenarios to `open_skeleton`, `pulse`, `narrow`, `headings` and `card` in the Skeleton acceptance module.
Record the host, delivery mode, viewport, observed values and differences. Keep the manual checks open until reviewed.

## Proposed named targets

The desktop driver reads `panel-title`, `panel-description` and `panel-detail-scroll`.
Each section uses `skeleton-text-` or `skeleton-card-` with `heading`, `intro`, `frame`, `first` and `second`.
The two remaining shapes use `skeleton-avatar` and `skeleton-media`.
The frame includes the outline. The driver matches each shape to a solid painted rectangle.
It checks focus, outgoing links and visible results after clicks. Check internal action counts separately.
