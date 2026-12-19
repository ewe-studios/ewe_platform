# BarChart — Read a cash surplus or deficit

## Context

This example shares `ChartStory`. Kit has no separate BarChart registration.
The example tracks the month and signed cash flow.

## Product goals

I can read a cash surplus or deficit in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read a cash surplus or deficit. The net amount includes the sign of each flow.

<!-- story-kit-preview-start -->
[![Radar examples above Monthly Revenue and Revenue by Region](../../design/explorer-review/reference/light/13-chart-page3.jpg)](../../design/explorer-review/reference/light/13-chart-page3.jpg)

Radar examples above Monthly Revenue and Revenue by Region. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Two months have flows of 30 and minus 10.

## Behaviours

- B1. I read their net flow. The net flow is 20.
- B2. I inspect the deficit month. Its value remains minus 10.
- B3. I compare the bars around zero. The deficit extends below zero and the surplus extends above zero.
- B4. I open Net Cash Flow. The legend distinguishes Surplus from Deficit.
- B5. I compare Orders and Refunds in the alignment examples. Orders grow upwards and Refunds hang from the top.

## Examples

### Example 1 — Read a cash surplus or deficit

#### Narratives

1. I read their net flow.
2. I check that the net flow is 20.

#### Activities

- I open Net Cash Flow.
- I confirm that the legend distinguishes Surplus from Deficit.

### Example 2 — I inspect the deficit month

One month has a deficit of 10.

#### Narratives

1. I inspect the deficit month.
2. I check that its value remains minus 10.

#### Activities

- I inspect the deficit month.
- Check that its value remains minus 10.

## Entities and aggregates

The BarChart example groups the month and signed cash flow. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

The net amount includes the sign of each flow. The legend identifies each cash flow sign.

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
