# Tooltip — Remove a hint with its control

## Context

A hint belongs to the first of two controls. I want to remove a hint with its control.

## Product goals

- Remove a hint with its control.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The tip on Remove me is visible. I remove its trigger. The tip disappears and the next control can receive focus.

<!-- story-kit-preview-start -->
[![Light theme. Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description)](../../design/explorer-review/reference/light/82-tooltip.jpg)](../../design/explorer-review/reference/light/82-tooltip.jpg)

Light theme. Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A hint belongs to the first of two controls. Open Tooltip with all hints closed. Scroll to Removed trigger. Hover over Remove me until its warning appears.

## Behaviours

- B1. When I move to the second control during the grace period, only the second hint remains.
- B2. I focus Info. The hint stays separate from the Info control name.
- B3. I remove its trigger. The tip disappears and the next control can receive focus.
- B4. When the removed trigger reaches its delayed opening time, no orphan hint appears.

- B5. I compare nine groups in the [light capture](checks/04-acceptance/visuals.md). I can read each hint without activating its control.
- B6. I copy “Hello, World!” and see Check change back to Copy.
- B7. I choose Restore button. Remove me returns without an old warning.

## Examples

### Positive example

#### Narratives

The tip on Remove me is visible. I remove its trigger. The tip disappears and the next control can receive focus.

#### Activities

1. I remove its trigger.
2. Check that the tip disappears and the next control can receive focus.

### Negative example

#### Narratives

I remove the trigger before its delay expires. When the removed trigger reaches its delayed opening time, no orphan hint appears.

#### Activities

1. Start with this condition. I remove the trigger before its delay expires.
2. The removed trigger reaches its delayed opening time.
3. Check that no orphan hint appears.

## Entities and aggregates

The Tooltip example keeps the trigger and its pending hint together. The application supplies the initial data.

## End

The tip disappears and the next control can receive focus. For the negative example, no orphan hint appears.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#tooltip)

Kit registers `TooltipStory` for this component. Implementation stays paused. These revisions do not grant approval.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
