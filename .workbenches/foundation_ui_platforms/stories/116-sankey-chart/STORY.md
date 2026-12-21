# SankeyChart — Trace a flow between accounts

## Context

This example shares `ChartStory`. Kit has no separate SankeyChart registration.
The example tracks the source, destination and amount.

## Product goals

I can trace a flow between accounts in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can trace a flow between accounts. Every flow connects a specific source and destination.

<!-- story-kit-preview-start -->
[![Final candles above both annual income statements](../../design/explorer-review/reference/light/13-chart-page17.jpg)](../../design/explorer-review/reference/light/13-chart-page17.jpg)

Final candles above both annual income statements. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

Revenue sends 60 to costs and 40 to profit.

## Behaviours

- B1. I trace the profit branch. The branch carries 40 from revenue to profit.
- B2. I inspect the costs branch. Its amount stays 60 and excludes profit.
- B3. I compare the two ribbons. The costs ribbon is wider and both ribbons meet their named destinations.
- B4. I inspect an income statement node. Its label identifies the account and amount.
- B5. I move to the next statement period. The heading and flows refer to that period.

## Examples

### Example 1 — Trace a flow between accounts

#### Narratives

1. I trace the profit branch.
2. I check that the branch carries 40 from revenue to profit.

#### Activities

- I inspect an income statement node.
- I confirm that its label identifies the account and amount.

### Example 2 — I inspect the costs branch

The branches carry 60 to costs and 40 to profit.

#### Narratives

1. I inspect the costs branch.
2. I check that its amount stays 60 and excludes profit.

#### Activities

- I inspect the costs branch.
- Check that its amount stays 60 and excludes profit.

## Entities and aggregates

The SankeyChart example groups the source, destination and amount. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Every flow connects a specific source and destination. Each statement reports only its own period.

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
