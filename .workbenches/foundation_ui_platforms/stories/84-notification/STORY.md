# Notification — Distinguish task notices

## Context

My dialog has focus and tasks A and B each have a notice. I want to distinguish task notices.

## Product goals

- Distinguish task notices.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I choose A Notification and B Notification in Keyed. I choose A Notification again. I see one notice for A and one for B. A becomes the newest notice.

<!-- story-kit-preview-start -->
[![Light theme. Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial)](../../design/explorer-review/reference/light/48-notification.jpg)](../../design/explorer-review/reference/light/48-notification.jpg)

Light theme. Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

My dialog has focus and tasks A and B each have a notice. For the gallery example, I choose A Notification and B Notification in Keyed.

## Behaviours

- B1. When I send another notice for A, one notice remains for each task and the dialog keeps focus.
- B2. I compare the two titles. The warning and error have distinct icons next to their titles.
- B3. I choose A Notification again. I see one notice for A and one for B. A becomes the newest notice.
- B4. In the Foundation base only, when the same cancellation arrives again, the task produces only one cancellation announcement.

## Examples

### Positive example

#### Narratives

I choose A Notification and B Notification in Keyed. I choose A Notification again. I see one notice for A and one for B. A becomes the newest notice.

#### Activities

1. Start with B newer than A and both notices visible.
2. Choose A Notification once.
3. Check that A moves to the front and B stays visible.

### Negative example

#### Narratives

I open a persistent Lifecycle notice and a manual notice. Dismiss All removes only the manual notice.

#### Activities

1. Start with the Click vs Close and manual notices visible.
2. Choose Dismiss All once.
3. Check that the Lifecycle notice remains alone.

## Entities and aggregates

The Notification example keeps the task key and its active notice together. The application supplies the initial data.

## End

I see one notice for A and one for B. A becomes the newest notice. For the negative example, only the Lifecycle notice remains.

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

Kit registers `NotificationStory` for this component. The revised plans await owner approval. Product work remains paused.

### Related children and dependencies

[94-toast](../94-toast/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery scope

I choose a location and a visible limit. I compare four message types with and without titles.
I replace one notice, retry a request and close a notice without activating its body.
I can override one location, send a system notice and read formatted content.
A manual notice stays until dismissal. The gallery has no cancellation button or task reset.
See the [measured layouts](checks/04-acceptance/visuals.md) and [all gallery cases](features/03-story.md#scenarios).
