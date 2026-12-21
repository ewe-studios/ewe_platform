# Bubble — Read chat examples and inspect a reply

## Context

I compare seven message treatments. I inspect grouped replies, reactions, links, expandable content, read status and failure details.

## Product goals

- Read chat examples and inspect a reply.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I move focus to the thumbs-up button with Tab. I press Space. The counts stay at 👍 2 and ✨ 1 without a selection change.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Reactions, Group](../../design/explorer-review/reference/light/09-bubble.jpg)](../../design/explorer-review/reference/light/09-bubble.jpg)

Light theme. Variants, Alignment, Reactions, Group. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Bubble and find Reactions. The unselected Like this message button shows 👍 2. The second reply shows ✨ 1 as text.

## Behaviours

- B1. The base passes an activation to a configured action. The gallery shows static counts.
- B2. I switch to right-to-left text. The reaction moves to the left edge of the same reply.
- B3. I press Space. The counts stay at 👍 2 and ✨ 1 without a selection change.
- B4. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Examples

### Positive example

#### Narratives

I move focus to the thumbs-up button with Tab. I press Space. The counts stay at 👍 2 and ✨ 1 without a selection change.

#### Activities

1. I use Tab to focus Like this message.
2. I press Space.
3. Both counts and the selection stay unchanged.

### Negative example

#### Narratives

The reaction starts unselected. When I move focus to the reaction without activating it, the selection and count stay unchanged.

#### Activities

1. I start with Like this message unselected.
2. I use Tab to move focus to Like this message without activating it.
3. The button shows keyboard focus. Both counts and the selection stay unchanged.

## Entities and aggregates

The Bubble example keeps the reply and its reaction count together. The application supplies the initial data.

## End

The counts stay at 👍 2 and ✨ 1 without a selection change. For the negative example, the selection and count stay unchanged.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#bubble)

Kit registers `BubbleStory` for this component. The current owner hold covers all product work.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
