# Skeleton — Compare the loading shapes

## Context

Both examples stay in the loading state. Separate base and styled fixtures can receive profile data.

## Product goals

- Compare the loading shapes.
- Compare the same examples in local and server views.

## Owner's outcome

The first bar fills its column and the second spans two thirds.

<!-- story-kit-preview-start -->
[![Light theme. Text, Card](../../design/explorer-review/reference/light/67-skeleton.jpg)](../../design/explorer-review/reference/light/67-skeleton.jpg)

Light theme. Text, Card. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Text shows a round placeholder.

## Behaviours

The base and styled examples supply their own data.

- B1. When the profile arrives, the profile replaces all loading shapes in reading order.
- B2. I inspect the loading profile in the text example. A round shape precedes a full line and a shorter line.

The gallery shows these independent examples.

- B3. I compare the two stacked Text bars. The first bar fills its column and the second spans two thirds.
- B4. I inspect the loading shapes. A 200-by-180-pixel media block sits above two 200-pixel bars.

## Examples

### Example 1 — I compare the two stacked Text bars

#### Narratives

Text shows a round placeholder.

#### Activities

1. I compare the two stacked Text bars.
2. The first bar fills its column and the second spans two thirds.

### Example 2 — I inspect the loading shapes

#### Narratives

Card is visible.

#### Activities

1. I inspect the loading shapes.
2. A 200-by-180-pixel media block sits above two 200-pixel bars.

## Entities and aggregates

Both examples stay in the loading state. Separate base and styled fixtures can receive profile data.

## Gallery checks

[Compare five cases](features/03-story.md#scenarios) in both modes. Use the [measured layout](checks/04-acceptance/visuals.md).
Check each description, the two-second pulse and narrow containment. Clicking a shape leaves the example loading.

## End

A 200-by-180-pixel media block sits above two 200-pixel bars.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#skeleton)

Kit registers `SkeletonStory` for this component. Product implementation remains paused.

### Related children and dependencies

[99-avatar](../99-avatar/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
