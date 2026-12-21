# Resizable gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/57-resizable.jpg)

Use the [section measurements and source rules](visuals.md).
Run all 20 cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/resizable/desktop.rs`) locally and through the in-process server.
Record each result separately. The registration order follows the [gallery cases](../../features/03-story.md#scenarios).
The driver uses a 1141 by 2500 viewport and allows one pixel for layout rounding.
The proposed pane names identify bounds. The corresponding names with a `-label` suffix identify text.
Missing names fail the check. They do not establish a visual difference by themselves.
