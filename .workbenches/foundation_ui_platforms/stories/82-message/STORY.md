# Message — Retry a file on the intended message

## Context

One conversation contains two messages and an unsent draft. I want to retry a file on the intended message.

## Product goals

- Retry a file on the intended message.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Retry has keyboard focus on the failed attachment. I press Enter. One retry starts and the unsent draft stays unchanged.

## Start

One conversation contains two messages and an unsent draft. For the gallery example, Retry has keyboard focus on the failed attachment.

## Behaviours

- B1. When I retry a failed file on the second message, only that file receives one retry request.
- B2. I reverse the reading direction. Its avatar and actions move with its text to the left.
- B3. I press Enter. One retry starts and the unsent draft stays unchanged.
- B4. When I move past Retry without activating it, no retry starts and both messages remain.

## Examples

### Positive example

#### Narratives

Retry has keyboard focus on the failed attachment. I press Enter. One retry starts and the unsent draft stays unchanged.

#### Activities

1. I press Enter.
2. Check that one retry starts and the unsent draft stays unchanged.

### Negative example

#### Narratives

Focus is on the retry command. When I move past Retry without activating it, no retry starts and both messages remain.

#### Activities

1. Start with this condition. Focus is on the retry command.
2. I move past Retry without activating it.
3. Check that no retry starts and both messages remain.

## Entities and aggregates

The Message example keeps the message and its attached file together. The application supplies the initial data.

## End

One retry starts and the unsent draft stays unchanged. For the negative example, no retry starts and both messages remain.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#message)

Kit registers `MessageStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[78-bubble](../78-bubble/STORY.md) · [77-attachment](../77-attachment/STORY.md) · [99-avatar](../99-avatar/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
