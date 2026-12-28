# SankeyChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The gallery shows an income statement. I inspect an income statement node. Confirm that its label identifies the account and amount.
- B5. Start with this condition. Another statement period is available. I move to the next statement period. Confirm that the heading and flows refer to that period.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Each statement reports only its own period.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate SankeyChart registration. Compare the two statement periods. Check the source, destination and amount on each branch against the period data.

[Kit visual references](../research/01-source.md#reference-images)

## Inspect Automotive in the shared gallery

Use [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) with the [Chart trace plan](../../102-chart/plans/03-story.md#trace-automotive-in-the-final-pair).
Read Automotive in both fiscal years. Show a blue swatch beside the amount.
Keep growth out of the tooltip. Point to the next period to replace the first reading.
Only a node accepts pointer input. A ribbon keeps its keyboard reading.

## Compare the two statement periods

Use [the paired footer examples](../features/03-story.md#scenario-reference-2)
and [the shared Chart plan](../../102-chart/plans/03-story.md#follow-the-last-candles-to-both-statements).
[Page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) shows fiscal year 2025 on the left and 2024 on the right.
Compare each heading, period, complete semibold headline and note with its own set of flow amounts.
The headline uses Automotive. Total Revenue includes the second incoming amount.
Verify the shared gallery in both desktop modes. Keep node label layout and ribbon emphasis separate.

## Arrange captions beside the annual flows

Use [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg)
and [the annual caption plan](../../102-chart/plans/03-story.md#read-annual-node-captions-on-21-december-2026).
[Issue 2860](https://github.com/ewe-studios/ewe_platform/issues/2860) covers the missing captions.
The [Kit layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/sankey_chart.rs#L445-L527)
and [text placement](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/sankey_chart.rs#L671-L733)
define the margins.

1. Keep other charts unchanged. Center each column. Put a source one column before its first destination.
2. Scale each ribbon by the square root of its value. Keep nodes and bands at least one pixel thick.
3. Use ten-pixel nodes and 40 pixels of vertical separation. Reserve a maximum of 20 percent on each side.
4. Place outside labels six pixels from the rectangle. Center intermediate labels two pixels above each node.
5. Use ten-pixel text with two pixels between lines. Clamp outside labels inside the drawing.
6. Use the same node bounds for painting, ribbon attachment and pointer selection. Verify both years in each mode.
