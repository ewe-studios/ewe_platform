# AreaChart — Compare visitor totals over time

## Context

This example shares `ChartStory`. Kit has no separate AreaChart registration.
The example tracks the date and visitor totals.

## Product goals

I can compare visitor totals over time in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can compare visitor totals over time. Each daily total includes only that day’s contributions.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../design/explorer-review/reference/dark/13-chart.jpg)](../../design/explorer-review/reference/dark/13-chart.jpg)

Visitors above Traffic Sources and Browser Share, with the next row below. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

One day has 20 desktop and 10 mobile visitors.

## Behaviours

- B1. I combine those visitor counts. The day totals 30 visitors.
- B2. I remove the mobile contribution. The day totals 20 without the old contribution.
- B3. I compare the two filled bands. The upper boundary shows their combined total.
- B4. I open Visitors. Desktop and Mobile share the April to June 2025 timeline.
- B5. I inspect Intraday Price. The chart leaves room for the rest of the day.

## Examples

### Example 1 — Compare visitor totals over time

#### Narratives

1. I combine those visitor counts.
2. I check that the day totals 30 visitors.

#### Activities

- I open Visitors.
- I confirm that Desktop and Mobile share the April to June 2025 timeline.

### Example 2 — I remove the mobile contribution

The day has 20 desktop and 10 mobile visitors.

#### Narratives

1. I remove the mobile contribution.
2. I check that the day totals 20 without the old contribution.

#### Activities

- I remove the mobile contribution.
- Check that the day totals 20 without the old contribution.

## Entities and aggregates

The AreaChart example groups the date and visitor totals. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Each daily total includes only that day’s contributions. Time labels delimit the reported interval.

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

[Chart](../102-chart/STORY.md) · [Plot](../109-plot/STORY.md)
