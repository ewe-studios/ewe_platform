# Toast — Pause a temporary notice

## Context

A temporary notice has a key and an expiry delay. I want to pause a temporary notice.

## Product goals

- Pause a temporary notice.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

A keyed notice has remained visible while paused beyond its delay. I resume the stack. The notice expires after its remaining time.

<!-- story-kit-preview-start -->
[![toast in the Kit gallery, 48-notification with light theme](../../design/explorer-review/reference/light/48-notification.jpg)](../../design/explorer-review/reference/light/48-notification.jpg)

toast in the Kit gallery, 48-notification with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

A temporary notice has a key and an expiry delay. For the gallery example, a keyed notice has remained visible while paused beyond its delay.

## Behaviours

- B1. When I send the same key again, one notice remains for that key.
- B2. I pause the visible stack. The current notice stays readable in its original position.
- B3. I resume the stack. The notice expires after its remaining time.
- B4. When the expiry time passes while the stack stays paused, the notice does not disappear.

## Examples

### Positive example

#### Narratives

A keyed notice has remained visible while paused beyond its delay. I resume the stack. The notice expires after its remaining time.

#### Activities

1. I resume the stack.
2. Check that the notice expires after its remaining time.

### Negative example

#### Narratives

I pause a notice before it expires. When the expiry time passes while the stack stays paused, the notice does not disappear.

#### Activities

1. Start with this condition. I pause a notice before it expires.
2. The expiry time passes while the stack stays paused.
3. Check that the notice does not disappear.

## Entities and aggregates

The Toast example keeps the notice key and remaining time together. The application supplies the initial data.

## End

The notice expires after its remaining time. For the negative example, the notice does not disappear.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#notification)

This example shares `NotificationStory`. Kit has no dedicated `ToastStory` registration. The proposed plans need owner approval before implementation.

### Related children and dependencies

[48-text](../48-text/STORY.md)
