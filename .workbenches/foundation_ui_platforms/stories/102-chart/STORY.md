# Chart — Read values across chart families

## Context

Kit registers `ChartStory` for this panel.
I compare 38 cards in eight groups. I can replay the visible charts without losing my place.

[Read all 38 cards in gallery order](features/03-story.md#read-all-38-chart-cards-in-order).
Each entry links to the original Kit image and its values.

I can distinguish two charts with the same title.
For example, Revenue by Region first shows a ring with five outer labels.
The later card shows five bars with matching colors and amounts.
I can [read individual values](features/03-story.md#read-values-with-the-pointer) without changing the data.

## Product goals

I can read values across chart families in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read values across chart families. Each summary follows its own series.

<!-- story-kit-preview-start -->
[![Light theme. Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../design/explorer-review/reference/light/13-chart.jpg)](../../design/explorer-review/reference/light/13-chart.jpg)

Light theme. Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A report contains cash flow and product scores.

## Behaviours

- B1. The application changes one product score. The summary reports the new score.
- B2. I read the report without a pointer. The signed cash flow remains available in the summary.
- B3. I compare the surplus and deficit bars. The bars extend on opposite sides of zero.
- B4. I scroll from Visitors to Traffic Sources. A pie follows the Visitors area display.
- B5. I scroll past the candle examples. The income statement flows follow the four candle cards.

## Examples

### Example 1 — Read values across chart families

#### Narratives

1. The application changes Alpha Performance from 88 to 94.
2. I read 94 for Alpha and 72 for Beta. The gallery itself uses fixed values.

#### Activities

- In Visitors, I read Desktop and Mobile from the same baseline. Each area shows its own count.
- I scroll from Visitors to Traffic Sources.
- I confirm that a pie follows the Visitors area display.
- In Visitors by Device, I see four segments in each daily bar. Their heights add to the daily total.

### Example 2 — I read the report without a pointer

January has a surplus of 9,000. June has a deficit of 900.

#### Narratives

1. I read the report without a pointer.
2. I check that the signed cash flow remains available in the summary.

#### Activities

- I read the report without a pointer.
- Check that the signed cash flow remains available in the summary.

## Entities and aggregates

The Chart example groups the series and summary. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Each summary follows its own series. Scrolling preserves the order of chart groups.

## Gallery comparison

I need the rendered charts to match the original Kit examples in both local and signed server views.
I can distinguish a change on the renewal date from a smooth trend with monthly observations.
I can see where trading stops and which part of the day has no price yet.
I can follow each income stream by color and distinguish the two years by their labels.

Use the [original drawing rules and images](features/03-story.md#compare-the-original-kit-drawings) for cards 1, 27, 28, 32, 37 and 38.
Check the local Kit implementation and its data before changing any of these cards.
Compare the rendered result with the reference at the same width and theme.
Check the settled view again after Replay. Record differences even when values and pointer readings pass.


[Visual checks](checks/04-acceptance/visuals.md) cover each group, toolbar action, period and note.
Compare the [data tables](checks/04-acceptance/values.md) in Local and signed Server modes.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Plot](../109-plot/STORY.md) · [AreaChart](../110-area-chart/STORY.md) · [BarChart](../111-bar-chart/STORY.md) · [LineChart](../112-line-chart/STORY.md) · [PieChart](../113-pie-chart/STORY.md) · [RadarChart](../114-radar-chart/STORY.md) · [CandlestickChart](../115-candlestick-chart/STORY.md) · [SankeyChart](../116-sankey-chart/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

### Follow a value with the pointer

I can follow each selected point when I move between values on any chart.
The [moving markers](features/03-story.md#follow-the-selected-points) identify each series by color.
I can still compare two values at the same position.
