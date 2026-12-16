# Bubble — React to a single reply

## Context

A reply has an unselected reaction at its end. I want to react to a single reply.

## Product goals

- React to a single reply.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I reached the thumbs-up reaction with Tab. I press Space. The reaction shows its selected state after one action.

## Start

A reply has an unselected reaction at its end. For the gallery example, I reached the thumbs-up reaction with Tab.

## Behaviours

- B1. When I activate the reaction, one reaction action occurs and the reply stays unselected.
- B2. I switch to right-to-left text. The reaction moves to the left edge of the same reply.
- B3. I press Space. The reaction shows its selected state after one action.
- B4. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Examples

### Positive example

#### Narratives

I reached the thumbs-up reaction with Tab. I press Space. The reaction shows its selected state after one action.

#### Activities

1. I press Space.
2. Check that the reaction shows its selected state after one action.

### Negative example

#### Narratives

The reaction starts unselected. When I move focus to the reaction without activating it, the selection and count stay unchanged.

#### Activities

1. Start with this condition. The reaction starts unselected.
2. I move focus to the reaction without activating it.
3. Check that the selection and count stay unchanged.

## Entities and aggregates

The Bubble example keeps the reply and its reaction count together. The application supplies the initial data.

## End

The reaction shows its selected state after one action. For the negative example, the selection and count stay unchanged.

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

Kit registers `BubbleStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
