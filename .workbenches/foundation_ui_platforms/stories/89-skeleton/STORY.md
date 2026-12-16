# Skeleton — Compare the loading shapes

## Context

Both examples stay in the loading state. Only the base example receives profile data.

## Product goals

- Compare the loading shapes.
- Compare the same examples in local and server views.

## Owner's outcome

The first bar fills its column and the second spans two thirds.

## Start

Text shows a round placeholder.

## Behaviours

The base and styled examples supply their own data.

- B1. When the profile arrives, the profile replaces all loading shapes in reading order.
- B2. I inspect the loading profile in the text example. A round shape precedes a full line and a shorter line.

The gallery shows these independent examples.

- B3. I compare the two adjacent bars. The first bar fills its column and the second spans two thirds.
- B4. I inspect the loading shapes. A 180-pixel media block sits above a full-width bar and a 200-pixel bar.

## Examples

### Example 1 — I compare the two adjacent bars

#### Narratives

Text shows a round placeholder.

#### Activities

1. I compare the two adjacent bars.
2. The first bar fills its column and the second spans two thirds.

### Example 2 — I inspect the loading shapes

#### Narratives

Card is visible.

#### Activities

1. I inspect the loading shapes.
2. A 180-pixel media block sits above a full-width bar and a 200-pixel bar.

## Entities and aggregates

Both examples stay in the loading state. Only the base example receives profile data.

## End

A 180-pixel media block sits above a full-width bar and a 200-pixel bar.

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

Kit registers `SkeletonStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[99-avatar](../99-avatar/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
