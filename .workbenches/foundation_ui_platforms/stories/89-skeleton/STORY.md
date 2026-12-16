# Skeleton — Read a loaded profile

## Context

A profile card waits for content. I want to read a loaded profile.

## Product goals

- Read a loaded profile.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The Card example has loaded its profile. I inspect its reading order. The loaded content appears once without any placeholder names.

## Start

A profile card waits for content. For the gallery example, the Card example has loaded its profile.

## Behaviours

- B1. When the profile arrives, the profile replaces all loading shapes in reading order.
- B2. I inspect the loading profile in the text example. A round shape precedes a full line and a shorter line.
- B3. I inspect its reading order. The loaded content appears once without any placeholder names.
- B4. When I press Tab while only loading shapes exist, focus skips every loading shape.

## Examples

### Positive example

#### Narratives

The Card example has loaded its profile. I inspect its reading order. The loaded content appears once without any placeholder names.

#### Activities

1. I inspect its reading order.
2. Check that the loaded content appears once without any placeholder names.

### Negative example

#### Narratives

Profile data has yet to arrive. When I press Tab while only loading shapes exist, focus skips every loading shape.

#### Activities

1. Start with this condition. Profile data has yet to arrive.
2. I press Tab while only loading shapes exist.
3. Check that focus skips every loading shape.

## Entities and aggregates

The Skeleton example keeps the loading state and its replacement content together. The application supplies the initial data.

## End

The loaded content appears once without any placeholder names. For the negative example, focus skips every loading shape.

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
