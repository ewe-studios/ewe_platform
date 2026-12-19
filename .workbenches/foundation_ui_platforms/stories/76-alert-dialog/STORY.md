# AlertDialog — Keep control of a destructive choice

## Context

A destructive confirmation protects my draft. I want to keep control of a destructive choice.

## Product goals

- Keep control of a destructive choice.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Discard Draft is open over my unsaved text. I choose Cancel. The prompt closes without a discard action.

<!-- story-kit-preview-start -->
[![Light theme. Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description](../../design/explorer-review/reference/light/04-alertdialog.jpg)](../../design/explorer-review/reference/light/04-alertdialog.jpg)

Light theme. Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A destructive confirmation protects my draft. For the gallery example, Discard Draft is open over my unsaved text.

## Behaviours

- B1. When I choose Cancel, the confirmation closes once and my draft remains.
- B2. I inspect the Discard Draft footer. Discard uses the danger style and Cancel has an outline.
- B3. I choose Cancel. The prompt closes without a discard action.
- B4. When I choose Close while the action is blocked, Sync in progress stays open without closing the dialog.

## Examples

### Positive example

#### Narratives

Discard Draft is open over my unsaved text. I choose Cancel. The prompt closes without a discard action.

#### Activities

1. I choose Cancel.
2. Check that the prompt closes without a discard action.

### Negative example

#### Narratives

I open Close During Sync while synchronization continues. When I choose Close while the action is blocked, Sync in progress stays open without closing the dialog.

#### Activities

1. Start with this condition. I open Close During Sync while synchronization continues.
2. I choose Close while the action is blocked.
3. Check that Sync in progress stays open without closing the dialog.

## Entities and aggregates

The AlertDialog example keeps the pending decision and its allowed actions together. The application supplies the initial data.

## End

The prompt closes without a discard action. For the negative example, Sync in progress stays open without closing the dialog.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#alertdialog)

Kit registers `AlertDialogStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[79-dialog](../79-dialog/STORY.md) · [02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Reference comparison

[Section measurements and open states](checks/04-acceptance/visuals.md) · [Local Kit image](../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 39 scenarios.
The light image shows seven full groups and part of Keyboard. Use source evidence for the remaining states.
The gallery reports choices through notifications. The Base check verifies that cancellation preserves application data.
