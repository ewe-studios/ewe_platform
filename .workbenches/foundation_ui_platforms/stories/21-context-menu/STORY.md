# Context Menu

## Context

I use Context Menu in an application to open actions for the target under the pointer.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Context Menu to open actions for the target under the pointer.

## Owner's outcome

I can open actions for the target under the pointer on each supported device.

<!-- story-kit-preview-start -->
[![context menu in the Kit gallery, 43-menu with light theme](../../design/explorer-review/reference/light/43-menu.jpg)](../../design/explorer-review/reference/light/43-menu.jpg)

context menu in the Kit gallery, 43-menu with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Context Menu control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Two named targets offer different context actions.
2. I request a context menu on the second target.
3. I observe that only the second target menu opens.

#### Activities

- I request a context menu on the second target.
- I confirm that only the second target menu opens.

### Example 2

#### Narratives

1. The context menu for area 1 is open.
2. I press Escape.
3. I observe that the area 1 menu closes and emits no action.

#### Activities

- I press Escape.
- I confirm that the area 1 menu closes and emits no action.

## Entities and aggregates

- ContextMenu holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the area 1 menu closes and emits no action.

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

- [Related gallery story](../19-menu/STORY.md)
