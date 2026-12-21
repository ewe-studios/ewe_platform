# Popup Menu

## Context

I use Popup Menu in an application to choose an enabled action from a transient list.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Popup Menu to choose an enabled action from a transient list.

## Owner's outcome

I can choose an enabled action from a transient list on each supported device.

<!-- story-kit-preview-start -->
[![popup menu in the Kit gallery, 43-menu with light theme](../../design/explorer-review/reference/light/43-menu.jpg)](../../design/explorer-review/reference/light/43-menu.jpg)

popup menu in the Kit gallery, 43-menu with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Popup Menu control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The popup contains Rename and disabled Delete Permanently.
2. I attempt to activate Delete Permanently.
3. I observe that the popup emits no action.

#### Activities

- I attempt to activate Delete Permanently.
- I confirm that the popup emits no action.

### Example 2

#### Narratives

1. The Menu panel shows the popup with Rename and Close.
2. I choose Rename.
3. I observe that the popup closes and the selected action is Rename.

#### Activities

- I choose Rename.
- I confirm that the popup closes and the selected action is Rename.

## Entities and aggregates

- PopupMenu holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the popup closes and the selected action is Rename.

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
