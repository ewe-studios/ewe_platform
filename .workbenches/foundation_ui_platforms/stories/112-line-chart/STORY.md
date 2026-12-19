# LineChart — Follow a monthly trend

## Context

This example shares `ChartStory`. Kit has no separate LineChart registration.
The example tracks the month and measured value.

## Product goals

I can follow a monthly trend in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can follow a monthly trend. Each month retains its own measurement.

<!-- story-kit-preview-start -->
[![Four line charts below Orders, with December on Conversion Rate](../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../design/explorer-review/reference/light/13-chart-page12.jpg)

Four line charts below Orders, with December on Conversion Rate. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

January has 3 deployments and February has 5.

## Behaviours

- B1. I select February. The reading gives 5 deployments.
- B2. I return to January. The reading no longer shows 5 and gives 3 deployments.
- B3. I compare a straight line with a stepped line. The stepped line holds each value until the next month.
- B4. I open Deploys. A dot identifies each monthly observation.
- B5. I open Active Subscriptions. The line changes in steps.

## Examples

### Example 1 — Follow a monthly trend

#### Narratives

1. I select February.
2. I check that the reading gives 5 deployments.

#### Activities

- I open Deploys.
- I confirm that a dot identifies each monthly observation.

### Example 2 — I return to January

I read 5 for February after 3 for January.

#### Narratives

1. I return to January.
2. I check that the reading no longer shows 5 and gives 3 deployments.

#### Activities

- I return to January.
- Check that the reading no longer shows 5 and gives 3 deployments.

## Entities and aggregates

The LineChart example groups the month and measured value. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Each month retains its own measurement. Each trend card shows its specified connection or point style.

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
