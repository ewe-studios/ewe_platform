# InputGroup gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/37-input-group.jpg)

Use [measurements and section checks](visuals.md). Only the first four sections have image evidence.
Run all 23 cases in Local and signed Server modes. Record unobserved effects separately.

The desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input_group/desktop.rs`) follow the scenario order.
The final two cases also check contextual actions and other drafts.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_input_group.rs`) uses proposed named targets with the `input-group-` prefix.
The driver keeps the image width and extends the height for pointer input. Compare absolute page positions at the original height separately.
