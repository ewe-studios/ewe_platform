# MessageScroller — Read earlier replies during a stream

## Context

I am reading message nine above the latest response. I want to read earlier replies during a stream.

## Product goals

- Read earlier replies during a stream.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Stream response is running while I read Message 9. I choose Latest. The view follows the growing response at the end.

## Start

I am reading message nine above the latest response. For the gallery example, Stream response is running while I read Message 9.

## Behaviours

- B1. When another part of the latest response arrives, message nine keeps its position and only one response grows.
- B2. I scroll away from the latest reply during a stream. The jump button appears without covering the current text.
- B3. I choose Latest. The view follows the growing response at the end.
- B4. When another part arrives before I choose Latest, the view stays on message nine.

## Examples

### Positive example

#### Narratives

Stream response is running while I read Message 9. I choose Latest. The view follows the growing response at the end.

#### Activities

1. I choose Latest.
2. Check that the view follows the growing response at the end.

### Negative example

#### Narratives

I am reading message nine during a stream. When another part arrives before I choose Latest, the view stays on message nine.

#### Activities

1. Start with this condition. I am reading message nine during a stream.
2. Another part arrives before I choose Latest.
3. Check that the view stays on message nine.

## Entities and aggregates

The MessageScroller example keeps the conversation and its visible row together. The application supplies the initial data.

## End

The view follows the growing response at the end. For the negative example, the view stays on message nine.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#messagescroller)

Kit registers `MessageScrollerStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[82-message](../82-message/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
