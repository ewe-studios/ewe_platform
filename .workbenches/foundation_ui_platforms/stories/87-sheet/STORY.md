# Sheet — Close a side panel

## Context

An end sheet opens from a settings button. I want to close a side panel.

## Product goals

- Close a side panel.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The end sheet is open in the current reading direction. I choose Cancel. The opener regains focus after each close.

## Start

An end sheet opens from a settings button. For the gallery example, the end sheet is open in the current reading direction.

## Behaviours

- B1. When I press Escape inside the sheet, the sheet closes once and the settings button regains focus.
- B2. I switch the end placement from left-to-right to right-to-left text. The panel moves from the right edge to the left edge.
- B3. I choose Cancel. The opener regains focus after each close.
- B4. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

## Examples

### Positive example

#### Narratives

The end sheet is open in the current reading direction. I choose Cancel. The opener regains focus after each close.

#### Activities

1. I choose Cancel.
2. Check that the opener regains focus after each close.

### Negative example

#### Narratives

A sheet blocks backdrop dismissal. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

#### Activities

1. Start with this condition. A sheet blocks backdrop dismissal.
2. I press the backdrop with overlay dismissal disabled.
3. Check that the sheet remains open.

## Entities and aggregates

The Sheet example keeps the open panel and its logical edge together. The application supplies the initial data.

## End

The opener regains focus after each close. For the negative example, the sheet remains open.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#sheet)

Kit registers `SheetStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
