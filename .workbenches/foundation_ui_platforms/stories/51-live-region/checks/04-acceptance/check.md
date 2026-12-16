# LiveRegion gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/42-liveregion.jpg)

## Run the nine examples

Use the [visual comparison](visuals.md) and executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/live_region/spec.rs`).
Run each case on a fresh Local desktop and a fresh signed Server desktop.
Record the mode, input, visible text, focus, accessibility result and visual differences.

Start speech before Save. Listen for one polite update after speech ends.
Repeat with Fail Save. Listen for one immediate interruption.
Repeat the failure and redraw. Expect silence. Save again and listen only for the new count.
Record these observations separately from the simulated desktop results.
