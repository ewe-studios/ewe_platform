# Accordion gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/02-accordion.jpg)

## Comparison

Use the [measured section checklist](visuals.md). The light image shows the initial state only.
Check all 27 standalone scenarios and the four Size examples on local and in-process server routes.
Each case opens a new gallery. Compare visible answers, expansion flags, bounds, image keys and painted outlines.
The proposed named elements are in `tests/acceptance/controls/accordion` and `tests/infra/simulated_accordion.rs` under the component explorer.
The existing example still uses the previous controls. Keep product verification open.
