# MessageScroller — Return to the growing reply

## Context

Streaming responses and Jumping to messages have separate reading positions.

## Product goals

- Return to the growing reply.
- Compare the same examples in local and server views.

## Owner's outcome

The newest text comes into view and the view follows the growing reply.

<!-- story-kit-preview-start -->
[![Light theme. Conversation, Streaming responses](../../design/explorer-review/reference/light/46-messagescroller.jpg)](../../design/explorer-review/reference/light/46-messagescroller.jpg)

Light theme. Conversation, Streaming responses. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I read earlier text while the response grows.

## Behaviours

The base and styled examples supply their own data.

- B1. When another part of the latest response arrives, the first message keeps its position and only one response grows.
- B2. I scroll away from the latest reply during a stream. The jump button appears without covering the current text.

The gallery shows these independent examples.

- B3. I choose the down arrow in Streaming responses. The newest text comes into view and the view follows the growing reply.
- B4. I choose Message 9. The ninth entry appears without moving the view in Streaming responses.

## Examples

### Example 1 — I choose the down arrow in Streaming responses

#### Narratives

I read earlier text while the response grows.

#### Activities

1. I choose the down arrow in Streaming responses.
2. The newest text comes into view and the view follows the growing reply.

### Example 2 — I choose Message 9

#### Narratives

Jumping to messages shows the first entry.

#### Activities

1. I choose Message 9.
2. The ninth entry appears without moving the view in Streaming responses.

## Entities and aggregates

Streaming responses and Jumping to messages have separate reading positions.

## End

The ninth entry appears without moving the view in Streaming responses.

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

[Seven sections, measured positions and comparison gaps](checks/04-acceptance/visuals.md)
