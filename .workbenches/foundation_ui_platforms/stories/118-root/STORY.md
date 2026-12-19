# Root — Keep keyboard focus in the active window

## Context

The window check uses `DialogStory` as its example. Kit has no separate Root registration. Use the dialog as a focus example across two windows.
The example tracks the window and focus target.

## Product goals

I can keep keyboard focus in the active window in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can keep keyboard focus in the active window. Keyboard focus stays within the active dialog while open.

<!-- story-kit-preview-start -->
[![root in the Kit gallery, 23-dialog-page2 with light theme](../../design/explorer-review/reference/light/23-dialog-page2.jpg)](../../design/explorer-review/reference/light/23-dialog-page2.jpg)

root in the Kit gallery, 23-dialog-page2 with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

A window has no focused control.

## Behaviours

- B1. I press Tab. The first available control receives focus.
- B2. I press Tab at the last stop in a modal dialog. Focus stays inside the dialog.
- B3. I move focus inside the dialog. The focus indicator follows the active dialog control.
- B4. I change language with a dialog open in one of two windows. The dialog remains in its original window.
- B5. I dismiss that dialog. Its trigger receives focus in the same window.

## Examples

### Example 1 — Keep keyboard focus in the active window

#### Narratives

1. I press Tab.
2. I check that the first available control receives focus.

#### Activities

- I change language with a dialog open in one of two windows.
- I confirm that the dialog remains in its original window.

### Example 2 — I press Tab at the last stop in a modal dialog

A dialog has keyboard focus.

#### Narratives

1. I press Tab at the last stop in a modal dialog.
2. I check that focus stays inside the dialog.

#### Activities

- I press Tab at the last stop in a modal dialog.
- Check that focus stays inside the dialog.

## Entities and aggregates

The Root example groups the window and focus target. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Keyboard focus stays within the active dialog while open. Dismissal restores focus in the originating window.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Dialog](../79-dialog/STORY.md) · [Sheet](../87-sheet/STORY.md) · [Notification](../84-notification/STORY.md)
