# Dialog — Cancel a form without losing work

## Context

A form opens above my existing draft. I want to cancel a form without losing work.

## Product goals

- Cancel a form without losing work.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Open Other Dialog placed a second dialog above the first. I press Escape. Only Other Dialog closes and the first dialog remains.

<!-- story-kit-preview-start -->
[![Light theme. Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading](../../design/explorer-review/reference/light/23-dialog.jpg)](../../design/explorer-review/reference/light/23-dialog.jpg)

Light theme. Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A form opens above my existing draft. For the gallery example, Open Other Dialog placed a second dialog above the first.

## Behaviours

- B1. When I cancel the form, the original draft remains and focus returns to the opener.
- B2. I scroll to the bottom of the dialog. The final content and the Cancel and Confirm buttons are reachable.
- B3. I press Escape. Only Other Dialog closes and the first dialog remains.
- B4. When I press Escape with keyboard dismissal disabled, the form stays open and Cancel remains available.

## Examples

### Positive example

#### Narratives

Open Other Dialog placed a second dialog above the first. I press Escape. Only Other Dialog closes and the first dialog remains.

#### Activities

1. I press Escape.
2. Check that only Other Dialog closes and the first dialog remains.

### Negative example

#### Narratives

The form blocks Escape. When I press Escape with keyboard dismissal disabled, the form stays open and Cancel remains available.

#### Activities

1. Start with this condition. The form blocks Escape.
2. I press Escape with keyboard dismissal disabled.
3. Check that the form stays open and Cancel remains available.

## Entities and aggregates

The Dialog example keeps the stack of forms and their opening controls together. The application supplies the initial data.

## End

Only Other Dialog closes and the first dialog remains. For the negative example, the form stays open and Cancel remains available.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#dialog)

Kit registers `DialogStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[28-input](../28-input/STORY.md) · [02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Dialog details

I open Basic Dialog, enter my name and date, then choose Open Other Dialog.
Escape returns me to my entries. Cancel returns me to Open Dialog. My separate draft still reads “keep me”.
I choose Run Action and see “You have clicked the TestAction.”

[Compare all nine sections and the desktop focus check](checks/04-acceptance/visuals.md).
