# Menu

## Context

I use Menu in an application to choose a named command.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Menu to choose a named command.

## Owner's outcome

I can choose a named command on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Popup Menu, Context Menu, Scrollable](../../design/explorer-review/reference/light/43-menu.jpg)](../../design/explorer-review/reference/light/43-menu.jpg)

Light theme. Popup Menu, Context Menu, Scrollable. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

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
3. I observe that the report reads “You have clicked Rename” and the menu closes.

#### Activities

- I choose Rename.
- I confirm that the report reads “You have clicked Rename” and the menu closes.

### Example 3

#### Narratives

1. I open Destructive Actions after I choose Rename.
2. I try Delete Permanently.
3. The disabled row leaves “You have clicked Rename” intact.

#### Activities

- I compare the disabled row with Delete and try to activate it.
- I check the previous report.

### Gallery examples

I open Edit for commands, links and checks. I right-click each of three regions for its own choices.
I scroll through 100 choices and compare the five-row menu.
Both show “Total 100 items”. The [29 examples](features/03-story.md#scenarios) specify each result.

[Closed Menu in the light theme](../../design/explorer-review/reference/light/43-menu.jpg)

## Entities and aggregates

- Menu holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the report reads “You have clicked Rename” and the menu closes.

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
