# Sheet — Close a side panel

## Context

I open a panel from a chosen edge. I want to close it and continue where I worked.

## Product goals

- Close a side panel.
- Keep the same outcome in Local and in-process Server modes.

## Owner's outcome

I open Right Sheet... from Placement. I choose Cancel. The opener regains focus after each close.

<!-- story-kit-preview-start -->
[![Light theme. Placement, Scrollable Sheet, Focus back test](../../design/explorer-review/reference/light/64-sheet.jpg)](../../design/explorer-review/reference/light/64-sheet.jpg)

Light theme. Placement, Scrollable Sheet, Focus back test. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Base uses Open settings. The gallery starts closed with Options, Placement, Scrollable Sheet and Focus back test.

## Behaviours

- B1. When I press Escape inside the sheet, the sheet closes once and the settings button regains focus.
- B2. I switch the end placement from left-to-right to right-to-left text. The panel moves from the right edge to the left edge.
- B3. I choose Cancel. The opener regains focus after each close.
- B4. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

## Examples

### Positive example

#### Narratives

I open Right Sheet... from Placement. I choose Cancel. The opener regains focus after each close.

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

Foundation supports a logical end edge. The four Kit triggers use physical edges.
The story keeps two drafts, a date, search results, a confirmed food and two overlay settings.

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

Kit registers `SheetStory` for this component. Product work stays paused. The revised plans need review.

### Related children and dependencies

[02-button](../02-button/STORY.md) · [28-input](../28-input/STORY.md) · [38-date-picker](../38-date-picker/STORY.md) · [59-list](../59-list/STORY.md) · [76-alert-dialog](../76-alert-dialog/STORY.md) · [84-notification](../84-notification/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

Verify signed Server delivery separately. The simulated desktop does not verify signatures.
