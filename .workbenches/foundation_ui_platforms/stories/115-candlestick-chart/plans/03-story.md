# CandlestickChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The candle cards share 40 sessions. I compare Daily and Every tenth label. Confirm that the second card shows fewer dates for the same 40 sessions.
- B5. Start with this condition. The final daily session has a closing price. I inspect the closing summary. Confirm that the closing value matches the last session.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Date spacing leaves the session count unchanged.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate CandlestickChart registration. Compare body ratios 0.5, 0.8 and 1.0. Compare label intervals of five and ten sessions.

[Kit visual references](../research/01-source.md#reference-images)

### Mark the selected session (#2902)

Use the [four candle cards](../../../design/explorer-review/reference/light/13-chart-page16.jpg) and the [session readings](../features/03-story.md#inspect-a-day-between-axis-labels).
Check the [point plan](../../102-chart/plans/03-story.md#verify-point-highlights-across-the-gallery-2897) separately from candle feedback.
Use the [Kit scale](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/candlestick_chart.rs#L273-L285) and the [selected band](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/candlestick_chart.rs#L532-L538).

1. Measure the first, fifth and last selected sessions on each card at two window widths.
2. Check that one band covers the plot height and stays clear of the date labels.
3. Center the band on the wick. Use 60 percent of the session spacing up to 30 points.
4. Use the foreground color at eight percent opacity. Check that the band disappears on exit.
5. Preserve all 40 prices, wick centers, body widths, date labels and tooltip rows.
6. Repeat the four cases in local and signed delivery. Keep the separate body width review in issue #2909.

[Run the two widths and compare each selection](../checks/03-acceptance/check.md).
