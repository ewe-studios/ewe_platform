# BarChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The cash flow contains both signs. I open Net Cash Flow. Confirm that the legend distinguishes Surplus from Deficit.
- B5. Start with this condition. The bar examples are open. I compare Orders and Refunds in the alignment examples. Confirm that Orders grow upwards and Refunds hang from the top.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The legend identifies each cash flow sign.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate BarChart registration. Compare signed, stacked, rounded and mixed bars. Check all four alignments and the diagonal and per-bar gradients.

[Kit visual references](../research/01-source.md#reference-images)

### Highlight the selected category

The owner approves the [category examples](../features/03-story.md#follow-a-category) on 21 December 2026.
Compare the [original category selection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/bar_chart.rs#L1105-L1207).

1. Use the foreground color at eight percent opacity. Keep the band inside the plot.
2. Follow the category axis with the original spring. Keep all text and gradient stops.
3. Verify selection on horizontal, vertical, reversed and signed bars in both desktop modes.
4. Check the complete device stack separately. Keep its four readings and total.
5. Check travel, release and reduced motion with the shared frame checks.
