# Notification — Distinguish task notices

## Context

My dialog has focus and tasks A and B each have a notice. I want to distinguish task notices.

## Product goals

- Distinguish task notices.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

A Notification and B Notification each appear once in Keyed. I choose A Notification again. Two notices appear with separate task labels.

## Start

My dialog has focus and tasks A and B each have a notice. For the gallery example, A Notification and B Notification each appear once in Keyed.

## Behaviours

- B1. When I send another notice for A, one notice remains for each task and the dialog keeps focus.
- B2. I compare the two titles. The warning and error have distinct icons next to their titles.
- B3. I choose A Notification again. Two notices appear with separate task labels.
- B4. When the same cancellation arrives again, the task produces only one cancellation announcement.

## Examples

### Positive example

#### Narratives

A Notification and B Notification each appear once in Keyed. I choose A Notification again. Two notices appear with separate task labels.

#### Activities

1. I choose A Notification again.
2. Check that two notices appear with separate task labels.

### Negative example

#### Narratives

A task has announced cancellation. When the same cancellation arrives again, the task produces only one cancellation announcement.

#### Activities

1. Start with this condition. A task has announced cancellation.
2. The same cancellation arrives again.
3. Check that the task produces only one cancellation announcement.

## Entities and aggregates

The Notification example keeps the task key and its active notice together. The application supplies the initial data.

## End

Two notices appear with separate task labels. For the negative example, the task produces only one cancellation announcement.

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

Kit registers `NotificationStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[94-toast](../94-toast/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
