# Popover — Close a temporary form

## Context

A form opens from a focused trigger. I want to close a temporary form.

## Product goals

- Close a temporary form.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Popup Form contains an unsaved edit. I press Escape. The form closes without submitting and Popup Form regains focus.

<!-- story-kit-preview-start -->
[![Light theme. Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)](../../design/explorer-review/reference/light/52-popover.jpg)](../../design/explorer-review/reference/light/52-popover.jpg)

Light theme. Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A form opens from a focused trigger. For the gallery example, Popup Form contains an unsaved edit.

## Behaviours

- B1. When I dismiss the form from inside, focus returns to the trigger.
- B2. I open a popover near the window boundary. The body and dismissal control stay within reach.
- B3. I press Escape. The form closes without submitting and Popup Form regains focus.
- B4. When I move focus outside before the form closes, the outside control keeps focus.

## Examples

### Positive example

#### Narratives

Popup Form contains an unsaved edit. I press Escape. The form closes without submitting and Popup Form regains focus.

#### Activities

1. I press Escape.
2. Check that the form closes without submitting and Popup Form regains focus.

### Negative example

#### Narratives

A form opens above another control. When I move focus outside before the form closes, the outside control keeps focus.

#### Activities

1. Start with this condition. A form opens above another control.
2. I move focus outside before the form closes.
3. Check that the outside control keeps focus.

## Entities and aggregates

The Popover example keeps the trigger and its temporary form together. The application supplies the initial data.

## End

The form closes without submitting and Popup Form regains focus. For the negative example, the outside control keeps focus.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#popover)

Kit registers `PopoverStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[93-popup](../93-popup/STORY.md) · [28-input](../28-input/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery examples

I open Popover. Default Open shows its message before I choose a trigger.
I compare Default, Form, List, Right click, Custom style, Async submenu, Boundary and Anchor in order.
I can close a form, choose a row, dismiss a secondary panel and read a menu result.
I compare the same wide popup in two panes. I switch Arrow on and off for eight positions.
Use the [19 cases](features/03-story.md#scenarios) and [visual checks](checks/04-acceptance/visuals.md) in both modes.
