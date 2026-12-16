# Checkbox gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/14-checkbox.jpg)

[Dark appearance · 14-checkbox](../../../../design/explorer-review/reference/dark/14-checkbox.jpg)

Use the [section measurements](visuals.md) for both images. Start a fresh desktop for each example.
Run the [executable examples](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/checkbox/desktop.rs) in Local and in-process Server modes.
Compare the six heading pairs, twelve values, eight file transitions and four indicator sizes.
Try Tab, Space, pointer actions, disabled Enter, supporting text and the separate link.
Fail on a wrong sibling value, duplicate activation, wrong destination or missing observation.
Record the mode and failing case. Review the remaining visual details separately.

The driver expects `checkbox-size` for the menu trigger.
It reads `-title` and `-description` on the checkbox-default, checkbox-unlabelled, checkbox-indeterminate, checkbox-disabled and checkbox-labels prefixes.
These named observations remain pending in the current product.
