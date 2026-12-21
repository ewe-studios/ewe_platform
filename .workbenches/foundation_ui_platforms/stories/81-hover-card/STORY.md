# HoverCard — Read a long preview

## Context

The pointer opens a documentation card. I want to read a long preview.

## Product goals

- Read a long preview.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Hover for documentation opened a card above the page. I scroll inside the card. I can read the remaining documentation without moving the parent page.

<!-- story-kit-preview-start -->
[![Light theme. Default, Rich Content, Long Content, Timing, Position](../../design/explorer-review/reference/light/33-hovercard.jpg)](../../design/explorer-review/reference/light/33-hovercard.jpg)

Light theme. Default, Rich Content, Long Content, Timing, Position. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The pointer opens a documentation card. For the gallery example, Hover for documentation opened a card above the page.

## Gallery order

I read Default, Rich Content, Long Content, Timing and Position in order.
I compare the fast and slow previews. I check which edge of each card meets its button.
[Light gallery](../../design/explorer-review/reference/light/33-hovercard.jpg) · [Section measurements](checks/04-acceptance/visuals.md)

## Behaviours

- B1. When I move from the link into its card, the card stays open during the crossing.
- B2. I scroll the long card to its final line. The last line is visible and the page keeps its position.
- B3. I scroll inside the card. I can read the remaining documentation without moving the parent page.
- B4. When I leave a slow trigger before its opening delay expires, no card appears after the delay.
- B5. I read the default text and Jason Lee’s profile without leaving the page.
- B6. I compare the two delays and six card positions in the [22 examples](features/03-story.md#scenarios).

## Examples

### Positive example

#### Narratives

Hover for documentation opened a card above the page. I scroll inside the card. I can read the remaining documentation without moving the parent page.

#### Activities

1. I scroll inside the card.
2. Check that I can read the remaining documentation without moving the parent page.

### Negative example

#### Narratives

The slow trigger is idle. When I leave a slow trigger before its opening delay expires, no card appears after the delay.

#### Activities

1. Start with this condition. The slow trigger is idle.
2. I leave a slow trigger before its opening delay expires.
3. Check that no card appears after the delay.

## Entities and aggregates

The HoverCard example keeps the trigger and its delayed preview together. The application supplies the initial data.

## End

I can read the remaining documentation without moving the parent page. For the negative example, no card appears after the delay.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#hovercard)

Kit registers `HoverCardStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[49-link](../49-link/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
