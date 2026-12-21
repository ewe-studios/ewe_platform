# GridLayout gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/31-gridlayout.jpg)

[Measured sections and manual checks](visuals.md) · [Executable scenarios](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/grid_layout/spec.rs)

Run each case on a fresh local desktop and a fresh desktop with an in-process server.
The registration list follows the 19 scenarios in file order. Compare both results with the same expectations.
The driver uses named targets for both grids. The current two-card example lacks the required targets.
Treat a missing target as a failed comparison. Keep product implementation on hold.
