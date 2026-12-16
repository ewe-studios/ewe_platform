# Alert — Dismiss a banner

## Context

A closable banner appears above a focused input. I want to dismiss a banner.

## Product goals

- Dismiss a banner.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The reporting and desktop update banners appear together. I close the read-only reporting banner. The reporting banner disappears and the desktop update notice remains.

## Start

A closable banner appears above a focused input. For the gallery example, the reporting and desktop update banners appear together.

## Behaviours

- B1. When I dismiss the banner, the banner closes once and the input keeps focus.
- B2. I compare a calendar alert with the payment error. The calendar icon accompanies the overlap title and the error keeps its own message.
- B3. I close the read-only reporting banner. The reporting banner disappears and the desktop update notice remains.
- B4. When I try to close the absent banner again, the close count stays at one.

## Examples

### Positive example

#### Narratives

The reporting and desktop update banners appear together. I close the read-only reporting banner. The reporting banner disappears and the desktop update notice remains.

#### Activities

1. I close the read-only reporting banner.
2. Check that the reporting banner disappears and the desktop update notice remains.

### Negative example

#### Narratives

The banner has already closed. When I try to close the absent banner again, the close count stays at one.

#### Activities

1. Start with this condition. The banner has already closed.
2. I try to close the absent banner again.
3. Check that the close count stays at one.

## Entities and aggregates

The Alert example keeps banner visibility and dismissal count together. The application supplies the initial data.

## End

The reporting banner disappears and the desktop update notice remains. For the negative example, the close count stays at one.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#alert)

Kit registers `AlertStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[103-icon](../103-icon/STORY.md) · [02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
