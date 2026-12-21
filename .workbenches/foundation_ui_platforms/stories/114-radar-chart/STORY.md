# RadarChart — Compare two product profiles

## Context

This example shares `ChartStory`. Kit has no separate RadarChart registration.
The example tracks the dimension and product score.

## Product goals

I can compare two product profiles in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can compare two product profiles. Scores belong to one product and dimension.

<!-- story-kit-preview-start -->
[![Plan Mix and Revenue by Region above the four radar cards](../../design/explorer-review/reference/light/13-chart-page2.jpg)](../../design/explorer-review/reference/light/13-chart-page2.jpg)

Plan Mix and Revenue by Region above the four radar cards. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Alpha and Beta score 3 and 5 on one dimension.

## Behaviours

- B1. I select Beta on that dimension. The score reads 5.
- B2. I change Alpha to 4. Beta still scores 5.
- B3. I compare both profiles on that spoke. The Beta point lies farther from the center.
- B4. I open Alpha vs Beta. Two filled profiles share the labeled spokes.
- B5. I open Beta Profile. The outline has no visible interior fill.

## Examples

### Example 1 — Compare two product profiles

#### Narratives

1. I select Beta on that dimension.
2. I check that the score reads 5.

#### Activities

- I open Alpha vs Beta.
- I confirm that two filled profiles share the labeled spokes.

### Example 2 — I change Alpha to 4

Alpha scores 3 and Beta scores 5.

#### Narratives

1. I change Alpha to 4.
2. I check that Beta still scores 5.

#### Activities

- I change Alpha to 4.
- Check that Beta still scores 5.

## Entities and aggregates

The RadarChart example groups the dimension and product score. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Scores belong to one product and dimension. The profile style distinguishes comparisons from an outline.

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
