# Feature: Chart — Story

<!-- kit-reference-start -->
## Kit reference for Chart

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/chart_story/chart_story.rs`.

Page title — **Chart**

Page description — “Beautiful Charts & Graphs.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[TrendingUp](../../../design/kit-icons/trending-up.svg) · [TrendingDown](../../../design/kit-icons/trending-down.svg) · [RotateCw](../../../design/kit-icons/rotate-cw.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/13-chart.jpg](../../../design/explorer-review/reference/light/13-chart.jpg) | 1141 × 1399 | 192, 591, 608, 1007, 1024 |
| [light/13-chart-page2.jpg](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page3.jpg](../../../design/explorer-review/reference/light/13-chart-page3.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page4.jpg](../../../design/explorer-review/reference/light/13-chart-page4.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page5.jpg](../../../design/explorer-review/reference/light/13-chart-page5.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page6.jpg](../../../design/explorer-review/reference/light/13-chart-page6.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page7.jpg](../../../design/explorer-review/reference/light/13-chart-page7.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page8.jpg](../../../design/explorer-review/reference/light/13-chart-page8.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page9.jpg](../../../design/explorer-review/reference/light/13-chart-page9.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page10.jpg](../../../design/explorer-review/reference/light/13-chart-page10.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337 |
| [light/13-chart-page11.jpg](../../../design/explorer-review/reference/light/13-chart-page11.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page12.jpg](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page13.jpg](../../../design/explorer-review/reference/light/13-chart-page13.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page14.jpg](../../../design/explorer-review/reference/light/13-chart-page14.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page15.jpg](../../../design/explorer-review/reference/light/13-chart-page15.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page16.jpg](../../../design/explorer-review/reference/light/13-chart-page16.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page17.jpg](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | 1141 × 1399 | 505, 522, 921, 954, 1353 |
| [dark/13-chart.jpg](../../../design/explorer-review/reference/dark/13-chart.jpg) | 1141 × 1399 | 192, 591, 608, 1007, 1024 |

### Read the stacked visitor series

The Visitors card covers April – June 2025. Desktop and Mobile are its two series. Keep these separate from the Traffic Source categories.

```gherkin
Scenario: Read the stacked visitor series
  Given I open the stacked area example
  When I follow the two series through the period
  Then the card identifies Desktop and Mobile
  And the caption uses visitors over the last three months
```

### Open Chart from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/13-chart.jpg)

The desktop sidebar places **Chart** at position 13, counting Introduction as the first page.
Searching for `chart` leaves only **Chart**. Keep the heading and status name equal to the selected row.

### Follow the first chart drawing

For charts with the standard entrance, the data draws over one second on first display.
The drawing advances quickly at the start and slows near the final shape. Keep labels, axes and bounds stable during the reveal.

Kit sources under `crates` — `component/src/theme/mod.rs`, `base/src/plot/appear.rs`.

### Live Kit observation on Mac

Replay is the page action. The drawn chart elements need the image and pointer observations for label placement.
<!-- kit-reference-end -->

## Context

This example tracks the series and summary. Kit registers `ChartStory` for this panel. Compare the eight groups in source order. Read 38 cards. Replay repeats the animation with the same data. The gallery has no score editor.

## Scenarios

```gherkin
Feature: Read values across chart families

  Rule: Scrolling preserves the order of chart groups

    Scenario: B4 — I scroll from Visitors to Traffic Sources
      Given the Chart gallery starts with Visitors
      When I scroll from Visitors to Traffic Sources
      Then a pie follows the stacked area display

    Scenario: B5 — I scroll past the candle examples
      Given the candle cards are visible
      When I scroll past the candle examples
      Then the income statement flows follow the four candle cards
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I scroll from Visitors to Traffic Sources | a pie follows the stacked area display |
| B5 | I scroll past the candle examples | the income statement flows follow the four candle cards |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Scrolling preserves the order of chart groups.

## Invariants

I1. Each summary follows its own series.
I2. Repeating an observation leaves the series and summary unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Replay | RotateCw precedes Replay on the persistent toolbar. Activation restarts chart animation. |
| Trend summaries | TrendingUp in success color or TrendingDown in danger color follows the corresponding trend text. Use a separate rounded square for each legend color. |

### Light · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)

[![Light · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/light/13-chart.jpg)](../../../design/explorer-review/reference/light/13-chart.jpg)

### Light · Plan Mix and Revenue by Region tail, Product Score, Alpha vs Beta, Review Grades, Beta Profile

[![Light · Plan Mix and Revenue by Region tail, Product Score, Alpha vs Beta, Review Grades, Beta Profile](../../../design/explorer-review/reference/light/13-chart-page2.jpg)](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

### Light · Product Score and Alpha vs Beta tail, Review Grades, Beta Profile, Monthly Revenue, Revenue by Region

[![Light · Product Score and Alpha vs Beta tail, Review Grades, Beta Profile, Monthly Revenue, Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

### Light · Review Grades and Beta Profile tail, Monthly Revenue, Revenue by Region, Visitors by Device, Signups

[![Light · Review Grades and Beta Profile tail, Monthly Revenue, Revenue by Region, Visitors by Device, Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

### Light · Monthly Revenue and Revenue by Region tail, Visitors by Device, Signups, Orders, Refunds

[![Light · Monthly Revenue and Revenue by Region tail, Visitors by Device, Signups, Orders, Refunds](../../../design/explorer-review/reference/light/13-chart-page5.jpg)](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

### Light · Visitors by Device and Signups tail, Orders, Refunds, Top Products, Page Views

[![Light · Visitors by Device and Signups tail, Orders, Refunds, Top Products, Page Views](../../../design/explorer-review/reference/light/13-chart-page6.jpg)](../../../design/explorer-review/reference/light/13-chart-page6.jpg)

### Light · Orders and Refunds tail, Top Products, Page Views, Net Cash Flow, Downloads

[![Light · Orders and Refunds tail, Top Products, Page Views, Net Cash Flow, Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg)](../../../design/explorer-review/reference/light/13-chart-page7.jpg)

### Light · Top Products and Page Views tail, Net Cash Flow, Downloads, gradient Refunds and Page Views

[![Light · Top Products and Page Views tail, Net Cash Flow, Downloads, gradient Refunds and Page Views](../../../design/explorer-review/reference/light/13-chart-page8.jpg)](../../../design/explorer-review/reference/light/13-chart-page8.jpg)

### Light · Net Cash Flow and Downloads tail, gradient Refunds, Page Views, Top Products and Sessions

[![Light · Net Cash Flow and Downloads tail, gradient Refunds, Page Views, Top Products and Sessions](../../../design/explorer-review/reference/light/13-chart-page9.jpg)](../../../design/explorer-review/reference/light/13-chart-page9.jpg)

### Light · Refunds and Page Views tail, Top Products, Sessions, diagonal gradient Orders

[![Light · Refunds and Page Views tail, Top Products, Sessions, diagonal gradient Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg)](../../../design/explorer-review/reference/light/13-chart-page10.jpg)

### Light · Top Products and Sessions tail, diagonal gradient Orders, Monthly Recurring Revenue, Conversion Rate

[![Light · Top Products and Sessions tail, diagonal gradient Orders, Monthly Recurring Revenue, Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page11.jpg)](../../../design/explorer-review/reference/light/13-chart-page11.jpg)

### Light · Orders tail, Monthly Recurring Revenue, Conversion Rate, Active Subscriptions, Deploys

[![Light · Orders tail, Monthly Recurring Revenue, Conversion Rate, Active Subscriptions, Deploys](../../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

### Light · Monthly Recurring Revenue and Conversion Rate tail, Active Subscriptions, Deploys, Active Users, Sessions

[![Light · Monthly Recurring Revenue and Conversion Rate tail, Active Subscriptions, Deploys, Active Users, Sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg)](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

### Light · Active Subscriptions and Deploys tail, Active Users, Sessions, Revenue vs Last Year, Intraday Price

[![Light · Active Subscriptions and Deploys tail, Active Users, Sessions, Revenue vs Last Year, Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg)](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

### Light · Active Users and Sessions tail, Revenue vs Last Year, Intraday Price, ACME Daily daily and narrow bodies

[![Light · Active Users and Sessions tail, Revenue vs Last Year, Intraday Price, ACME Daily daily and narrow bodies](../../../design/explorer-review/reference/light/13-chart-page15.jpg)](../../../design/explorer-review/reference/light/13-chart-page15.jpg)

### Light · Revenue vs Last Year and Intraday Price tail, ACME Daily daily, narrow bodies, wide bodies and every tenth label

[![Light · Revenue vs Last Year and Intraday Price tail, ACME Daily daily, narrow bodies, wide bodies and every tenth label](../../../design/explorer-review/reference/light/13-chart-page16.jpg)](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

### Light · ACME Daily first pair tail, wide bodies and every tenth label, both TSLA Income Statement flows

[![Light · ACME Daily first pair tail, wide bodies and every tenth label, both TSLA Income Statement flows](../../../design/explorer-review/reference/light/13-chart-page17.jpg)](../../../design/explorer-review/reference/light/13-chart-page17.jpg)

### Dark · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)

[![Dark · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#chart) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

For each card, compare its labels and geometry. Where selection is enabled, match the guide to the selected value.
Fiscal year (FY) identifies the reporting period.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Chart group 1 | The Visitors card starts the gallery with two stacked series. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606) |
| 02 Chart group 2 | The four pie cards follow Visitors. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 03 Chart group 3 | The four radar cards follow the pies. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 04 Chart group 4 | The fifteen bar cards follow the radar group. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 05 Chart group 5 | Four line cards follow the bars. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 06 Chart group 6 | The next four cards show areas over time. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 07 Chart group 7 | Four candle cards share the same 40 sessions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 08 Chart group 8 | Two annual statements close the gallery in descending year order. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1634) |
| 09 AreaStacked | Desktop and Mobile share the same date axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606) |
| 10 Pie | Traffic Sources uses full slices for visitor counts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 11 PieDonut | Browser Share leaves the center open. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 12 PiePadAngle | Plan Mix separates the account slices with gaps. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 13 PieLabel | Revenue by Region labels slices with region names. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 14 Radar | Product Score shows the Alpha profile. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 15 RadarMultiple | Alpha and Beta share the same dimensions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 16 RadarDots | Review Grades marks each Alpha value with a dot. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 17 RadarLinesOnly | Beta Profile uses an outline without a visible fill. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 18 Bar | Monthly Revenue shows money on the value axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 19 BarMixed | Revenue by Region uses different colors for different regions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 20 BarStacked | Visitors by Device stacks Desktop, Mobile, Tablet and Watch. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 21 BarRounded | Signups has rounded bars and abbreviated counts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 22 BarBottomAligned | Orders rise from the bottom axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 23 BarTopAligned | Refunds hang from the top axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 24 BarLeftAligned | Top Products extends right from the left edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 25 BarRightAligned | Page Views extends left from the right edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 26 BarNegative | Net Cash Flow places deficits and surpluses on opposite sides of zero. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 27 BarGradientBottom | Downloads uses a bottom-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 28 BarGradientTop | Refunds uses a top-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 29 BarGradientLeft | Page Views uses a left-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 30 BarGradientRight | Top Products uses a right-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 31 BarGradientPerBar | Each Sessions bar carries its own gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 32 BarGradientDiagonal | Orders shows a diagonal gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 33 Line | Monthly Recurring Revenue connects consecutive monthly amounts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 34 LineLinear | Conversion Rate uses straight segments. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 35 LineStepAfter | Active Subscriptions holds the previous level until the next step. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 36 LineDots | Deploys marks each monthly value with a dot. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 37 Area | Active Users fills the area below the monthly series. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 38 AreaLinear | Sessions uses straight boundaries between monthly points. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 39 AreaGradient | Revenue vs Last Year distinguishes 2024 from 2025. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 40 AreaInProgress | Intraday Price leaves room for the remaining minutes. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 41 Candlestick | Daily shows the opening and closing prices for each session. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 42 CandlestickNarrow | Narrow bodies use half the available width. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 43 CandlestickWide | Wide bodies use the full width. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 44 CandlestickTickMargin | Every tenth label retains all forty sessions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 45 FY 2025 | Automotive contributes 82.056 billion dollars to the 2025 statement. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L5) |
| 46 FY 2024 | Automotive contributes 87.604 billion dollars to the 2024 statement. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L179) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery contract

[Visual checks for every group](../checks/04-acceptance/visuals.md) · [Values](../checks/04-acceptance/values.md) · [Gallery scenarios](../checks/04-acceptance/gallery.feature)

Check 24 scenarios and the four rows of the resize outline in both delivery modes.
Reject extra controls, missing periods, incorrect data, clipped cards and an incomplete final row.
The final row of bars at two columns contains one full-width Orders card.
