# Menu

## Context

I use Menu in an application to choose a named command.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Menu to choose a named command.

## Owner's outcome

I can choose a named command on each supported device.

## Start

I open the application and find the Menu control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Search is bound to one action in the menu and shortcut map.
2. I invoke Search from each input path.
3. I observe that both paths emit the same named action exactly once.

#### Activities

- I invoke Search from each input path.
- I confirm that both paths emit the same named action exactly once.

### Example 2

#### Narratives

1. The menu sample has an enabled Rename row.
2. I choose Rename.
3. I observe that the action display identifies Rename and the menu closes.

#### Activities

- I choose Rename.
- I confirm that the action display identifies Rename and the menu closes.

## Entities and aggregates

- Menu holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the action display identifies Rename and the menu closes.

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
- [AppMenuBar](../20-app-menu-bar/STORY.md)
- [ContextMenu](../21-context-menu/STORY.md)
- [PopupMenu](../22-popup-menu/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
