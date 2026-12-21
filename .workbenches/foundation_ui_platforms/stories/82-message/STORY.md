# Message — Distinguish the failed response from the attachment

## Context

Retry belongs to the failed response. Open belongs to the attached document.

## Product goals

- Distinguish the failed response from the attachment.
- Compare the same examples in local and server views.

## Owner's outcome

Failed to send and Retry appear together below that response.

<!-- story-kit-preview-start -->
[![Light theme. Alignment, Avatar, Header and footer, Actions](../../design/explorer-review/reference/light/45-message.jpg)](../../design/explorer-review/reference/light/45-message.jpg)

Light theme. Alignment, Avatar, Header and footer, Actions. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Actions shows “The response could not be sent.”.

## Behaviours

The base and styled examples supply their own data.

- B1. When I retry a failed file on the second message, only that file receives one retry request.
- B2. I reverse the reading direction. Its avatar and actions move with its text to the left.

The gallery shows these independent examples.

- B3. I inspect its footer. Failed to send and Retry appear together below that response.
- B4. I inspect the file. The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open.

## Examples

### Example 1 — I inspect its footer

#### Narratives

Actions shows “The response could not be sent.”.

#### Activities

1. I inspect its footer.
2. Failed to send and Retry appear together below that response.

### Example 2 — I inspect the file

#### Narratives

Attachment shows the sales dashboard reply.

#### Activities

1. I inspect the file.
2. The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open.

## Entities and aggregates

Retry belongs to the failed response. Open belongs to the attached document.

## End

The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open.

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

## Gallery sequence

Compare Alignment, Avatar, Header and footer, Actions, Attachment, Multiple bubbles, Group, Custom style and Ghost surface in order.
Follow the [17 examples](features/03-story.md#scenarios) and [visual checks](checks/04-acceptance/visuals.md).
The gallery has no draft editor or file retry. Its buttons have no application handlers.
