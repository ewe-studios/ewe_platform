# PieChart — Compare shares of a total

## Context

This example shares `ChartStory`. Kit has no separate PieChart registration.
The example tracks the category and share.

## Product goals

I can compare shares of a total in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can compare shares of a total. A share uses the total across all sources.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../design/explorer-review/reference/dark/13-chart.jpg)](../../design/explorer-review/reference/dark/13-chart.jpg)

Visitors above Traffic Sources and Browser Share, with the next row below. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Two sources have 30 and 70 visitors.

## Behaviours

- B1. I read the first share. The first source accounts for 30 percent.
- B2. I inspect the second source. The first share does not replace the second share of 70 percent.
- B3. I compare a disk with a ring. The ring leaves its center open and the disk fills it.
- B4. I compare Traffic Sources and Browser Share. The first uses a disk and the second uses a ring.
- B5. I open Revenue by Region in the pie group. Each labeled slice identifies its region.

## Examples

### Example 1 — Compare shares of a total

#### Narratives

1. I read the first share.
2. I check that the first source accounts for 30 percent.

#### Activities

- I compare Traffic Sources and Browser Share.
- I confirm that the first uses a disk and the second uses a ring.

### Example 2 — I inspect the second source

The second source accounts for 70 of 100 visitors.

#### Narratives

1. I inspect the second source.
2. I check that the first share does not replace the second share of 70 percent.

#### Activities

- I inspect the second source.
- Check that the first share does not replace the second share of 70 percent.

## Entities and aggregates

The PieChart example groups the category and share. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A share uses the total across all sources. Each pie card retains its category labels or legend.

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
