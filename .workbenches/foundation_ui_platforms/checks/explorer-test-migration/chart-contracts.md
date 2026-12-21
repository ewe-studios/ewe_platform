# Chart test migration

Issue [#2510](https://github.com/ewe-studios/ewe_platform/issues/2510) moves two integration checks from
[the earlier desktop Chart review](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L271-L391).
The [Chart story](../../stories/102-chart/STORY.md) and [Explorer plan](../../plans/component-explorer.md) define the scope.

| Old test | Replacement | Test target and environment |
| --- | --- | --- |
| `chart_styles_change_the_painted_geometry` | [Desktop geometry](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_simulated_desktop.rs#L9) | `desktop_headless` runs simulated desktop with Local and in-process Server delivery at 640 by 760 pixels. |
| `chart_gradients_change_opacity_and_preserve_per_bar_color` | [Bar drawing](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_drawing.rs#L5) | `integration` checks drawing data from the public component. It needs no desktop feature. |

The desktop test scrolls named plots into view. It measures painted points relative to the plot origin.
The [desktop fixture](../../../../backends/foundation_ui/examples/component_explorer/tests/infra/chart_desktop.rs)
also supplies the panel and scroll behavior for the Chart interaction checks.

| Original assertion group | Expected observation | Related feature |
| --- | --- | --- |
| Pie geometry | The ring has more points than the disk. Slice padding moves the first point. A label has a leader line. | [PieChart style](../../stories/113-pie-chart/features/02-styled-component.md#scenarios), [PieChart story](../../stories/113-pie-chart/features/03-story.md#scenarios) |
| Radar geometry | The filled profile has at least three points. A dot has more than four points. The outline has three points and no fill mark. | [RadarChart story](../../stories/114-radar-chart/features/03-story.md#scenarios) |
| Bar geometry | Rounded bars have more than four points. Across four alignments, solid and gradient bars extend in the expected directions. | [BarChart story](../../stories/111-bar-chart/features/03-story.md#scenarios) |
| Negative bar | The second point is left of the first point. | [Chart style](../../stories/102-chart/features/02-styled-component.md#scenarios), [BarChart style](../../stories/111-bar-chart/features/02-styled-component.md#scenarios) |
| Bar band geometry | Each checked band has at least three points. At least one edge of the diagonal band changes both coordinates. | [BarChart style](../../stories/111-bar-chart/features/02-styled-component.md#scenarios) |
| Line geometry | The smooth path has more points than the straight path. The step goes horizontally, then vertically. The dot has more than four points. | [LineChart style](../../stories/112-line-chart/features/02-styled-component.md#scenarios), [LineChart story](../../stories/112-line-chart/features/03-story.md#scenarios) |
| Area geometry | The smooth area has more points than the linear area. The gradient band has at least three points. The partial series ends earlier. | [AreaChart story](../../stories/110-area-chart/features/03-story.md#scenarios) |
| Candlestick geometry | The narrow body is narrower than the default. The wide body is wider. The date margin moves the first wick right. | [CandlestickChart style](../../stories/115-candlestick-chart/features/02-styled-component.md#scenarios), [CandlestickChart story](../../stories/115-candlestick-chart/features/03-story.md#scenarios) |
| Bar drawing | Opacity rises from the first band to the last. Monday and Tuesday have different colors only in the per-bar fill. | [BarChart style](../../stories/111-bar-chart/features/02-styled-component.md#scenarios) |

The style examples give context for these measurements. The checks cover the listed geometry and drawing observations.
The [Chart interaction migration](chart-interactions.md) maps the three retired review tests for reading order, visits and annual flows.

## Earlier verification

The earlier run used these commands on the arm64 Mac with the configured Cargo cache and worktree target.

```sh
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance chart_
cargo test --locked -p component_explorer --test integration panels::chart_drawing::chart_gradients_change_opacity_and_preserve_per_bar_color -- --exact
```

At this stage of the migration, the desktop filter passed all six tests on macOS. The geometry test used both configured delivery modes.
The drawing test passed in the standard integration target. Both moved tests passed again after source restoration.
A source comparison confirmed that both moved test bodies and all three retained review bodies match their original text.

## Controlled failures

Each change replaces one observation. The test must fail at the assertion for that observation.

| Check | Temporary observation | Result |
| --- | --- | --- |
| Bar opacity | Read the first band's opacity as the last band's opacity. | The strict increase assertion failed at `chart_drawing.rs:39`. |
| Per-bar colors | Read Monday's color as Tuesday's color. | The color distinction assertion failed at `chart_drawing.rs:40`. |
| Pie ring geometry | Read the disk's points as the ring's points. | The point count assertion failed at `chart_simulated_desktop.rs:25`. |

Each probe failed at its intended assertion. The test sources contain the original observations.
