# ThemeColors gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)
- [View 2](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)
- [View 3](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)
- [View 4](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)

[Measured layout and full color list](visuals.md) · [Visual reference check](../02-visual-reference/check.md)

Use a fresh Local and in-process Server desktop for each case. Signed Server needs separate evidence.
The test directory is `backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/theme_colors/`.
The driver uses `tests/infra/simulated_theme_colors.rs`. It expects named controls and ordered sample slots.
The cases follow gallery order. The final four check empty results, every displayed value, the category prompt and checkerboard paint.
Registration and execution belong to the coordinator. No product result follows from a record check.
