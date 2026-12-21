# HoverCard gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

[Compare each section](visuals.md) with the light capture at 1141 by 1399 pixels.
Run the 22 desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/hover_card/mod.rs`) in Local and in-process Server modes.
Record each mode separately. Expect 44 passing cases after implementation.
Use the driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_hover_card.rs`) for pointer, clock and scroll input.
The driver uses proposed named targets with the `hover-card-` prefix. Product support and execution remain open.
Record each manual comparison from the visual checks separately.

The desktop driver uses `crate::explorer(true)` for the in-process Server.
External signed Server evidence requires a separate run and remains open.
