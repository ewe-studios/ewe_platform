# Plot — Locate a value on a plot

## Context

This example shares `ChartStory`. Kit has no separate Plot registration. Plot supplies the scale and guide for the shared example.
The example tracks the scale and selected point.

## Product goals

I can locate a value on a plot in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can locate a value on a plot. A linear position requires distinct domain endpoints.

<!-- story-kit-preview-start -->
[![Monthly Revenue and regional bars above Visitors by Device and Signups](../../design/explorer-review/reference/light/13-chart-page4.jpg)](../../design/explorer-review/reference/light/13-chart-page4.jpg)

Monthly Revenue and regional bars above Visitors by Device and Signups. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Values from 1 to 3 map to positions from 100 to 0.

## Behaviours

- B1. I locate value 2. Its position is 50.
- B2. I request a position when both endpoints equal 2. The scale supplies no position.
- B3. I move from one point to another. The guide and floating value move to the second point together.
- B4. I inspect two months on the revenue line. The displayed amount follows the selected month.
- B5. I clear the selection. The temporary value closes.

## Examples

### Example 1 — Locate a value on a plot

#### Narratives

1. I locate value 2.
2. I check that its position is 50.

#### Activities

- I inspect two months on the revenue line.
- I confirm that the displayed amount follows the selected month.

### Example 2 — I request a position when both endpoints equal 2

The only domain value is 2.

#### Narratives

1. I request a position when both endpoints equal 2.
2. I check that the scale supplies no position.

#### Activities

- I request a position when both endpoints equal 2.
- Check that the scale supplies no position.

## Entities and aggregates

The Plot example groups the scale and selected point. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A linear position requires distinct domain endpoints. Clearing selection removes the temporary reading.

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

[Chart](../102-chart/STORY.md)
