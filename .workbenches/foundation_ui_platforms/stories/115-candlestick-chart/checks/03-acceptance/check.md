# Inspect a selected trading session

Use [the session examples](../../features/03-story.md#inspect-a-day-between-axis-labels) and the [four original cards](../../../../design/explorer-review/reference/light/13-chart-page16.jpg).
The [Chart examples](../../../102-chart/checks/04-acceptance/prices.md) give the prices and the expected body widths.

## Source

The [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1286-L1299) supplies four body ratios.
[The chart](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/candlestick_chart.rs#L273-L285) reserves 40 percent of the interval for spacing.
[The scale](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/plot/scale/band.rs#L51-L57) gives the remaining width to the band.
The [30-point maximum](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/mod.rs#L233) applies before the body ratio.
The [selected band](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/candlestick_chart.rs#L532-L538) uses this same width for all four cards.
[The overlay](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/plot/tooltip.rs#L124-L130) uses the foreground at eight percent opacity.

## Examples

| Card | Reference window | Narrow window | Date labels |
| --- | --- | --- | --- |
| Daily | `daily_prices` | `daily_prices_compact` | Every fifth day |
| Narrow bodies | `narrow_daily_prices` | `narrow_daily_prices_compact` | Every fifth day |
| Wide bodies | `wide_daily_prices` | `wide_daily_prices_compact` | Every fifth day |
| Every tenth label | `sparse_daily_prices` | `sparse_daily_prices_compact` | Every tenth day |

Use the 1141-point and 640-point desktop windows in local and signed delivery.
Run the tests from the project root on macOS.

```sh
cargo test --profile uat --locked --offline -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- daily_prices
```

1. Inspect Jun 2, [Jun 6](../../features/03-story.md#scenario-reference-1) and Jul 25 on each card.
2. Confirm one vertical band covers the plot height and ends above the dates.
3. Compare its center with the wick. Allow half a point for screen rounding.
4. Check the price box against all four values in each example.
5. Move outside the plot. Confirm that no band remains.

Keep the 40 wick centers and the body widths in the current examples.
[Issue 2909](https://github.com/ewe-studios/ewe_platform/issues/2909) tracks the separate difference in the body scale.

## Observations on macOS

Both modes at `c9238f3e1` painted a one-point line at 66.7 percent opacity on Jun 2.
The new Daily check rejected this line in both modes.

The corrected build passed all 16 candle checks. Both Intraday Price checks also passed.
Both desktop modes retained all prices and the session positions at the two widths.
The driver read the painted rectangles at the window scale. Each selected session had one band.
Each band used eight percent opacity. No band remained after exit.
The tests used the default theme and reduced motion. They did not measure animation between sessions.
Strict Clippy and the story coverage check passed.
