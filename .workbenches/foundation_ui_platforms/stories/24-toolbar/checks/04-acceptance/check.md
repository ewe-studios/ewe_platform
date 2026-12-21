# Toolbar gallery review

[17 scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs)

Compare [the original light capture](../../../../design/explorer-review/reference/light/81-toolbar.jpg) with the [section measurements](visuals.md).
Use a fresh English window for each scenario.
Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/toolbar/mod.rs`) in Local and in-process Server modes.
Read the cases in scenario order. Expect 17 results per mode.
Record each failure with its action, expected value and actual value. Missing targets fail the case.
Check external signed Server delivery separately. An in-process run cannot establish that result.
Record manual observations for each [remaining visual check](visuals.md#evidence-still-required).

## Follow-up checks in the desktop cases

- After Choose XSmall, select Small. Check the size label and mark. Restore Medium and verify the original heights and values.
- After Try to open Market, clear Disabled. Open Market and check all four choices in their original order.
