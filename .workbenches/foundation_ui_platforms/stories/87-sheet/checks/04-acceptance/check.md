# Sheet gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs)

Compare the closed page with the [measurements](visuals.md). Check open states against Kit source.
Run the examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sheet/spec.rs`) in Local and in-process Server modes.
Each case starts fresh. The first 23 follow the feature order. Three more check pass-through, tooltip and all foods.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_sheet.rs`) uses proposed sheet-prefixed targets.
Record registration, execution and visual evidence separately. Product work stays paused.

- [View 1](../../../../design/explorer-review/reference/light/64-sheet.jpg)

Verify signed Server delivery separately. The simulated desktop does not verify signatures.
