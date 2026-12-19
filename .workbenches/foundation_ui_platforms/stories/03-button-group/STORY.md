# Button Group

## Context

I use Button Group in an application to choose one action in a joined row.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Button Group to choose one action in a joined row.

## Owner's outcome

I can choose one action in a joined row on each supported device.

<!-- story-kit-preview-start -->
[![Horizontal, vertical and selection groups in the second Button image](../../design/explorer-review/reference/light/10-button-page2.jpg)](../../design/explorer-review/reference/light/10-button-page2.jpg)

Horizontal, vertical and selection groups in the second Button image. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Button Group control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. A single-choice group has Left selected and Right enabled.
2. I activate Right.
3. I observe that Right becomes selected and Left clears.

#### Activities

- I activate Right.
- I confirm that Right becomes selected and Left clears.

### Example 2

#### Narratives

1. The Button panel shows horizontal and vertical groups.
2. I activate Three in the vertical group.
3. I observe that only the vertical Three control emits its action.

#### Activities

- I activate Three in the vertical group.
- I confirm that only the vertical Three control emits its action.

## Entities and aggregates

- ButtonGroup holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that only the vertical Three control emits its action.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check records and source links. |

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

I own my input choices. The control reports the result.
The host owns device input. The gallery owns its route and fixture.
See the [source evidence](research/01-source.md).

- [Related gallery story](../02-button/STORY.md)
