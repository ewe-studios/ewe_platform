# Toolbar

## Context

I use Toolbar in an application to use editing commands and pickers in one row.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Toolbar to use editing commands and pickers in one row.

## Owner's outcome

I can use editing commands and pickers in one row on each supported device.

## Start

I open the application and find the Toolbar control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Bold is clear and a font picker has a selected value.
2. I activate Bold.
3. I observe that Bold becomes pressed and the font stays selected.

#### Activities

- I activate Bold.
- I confirm that Bold becomes pressed and the font stays selected.

### Example 2

#### Narratives

1. Bold is pressed and the Market list is open.
2. I choose a market.
3. I observe that Bold stays pressed and the Market trigger shows the chosen value.

#### Activities

- I choose a market.
- I confirm that Bold stays pressed and the Market trigger shows the chosen value.

## Entities and aggregates

- Toolbar holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Bold stays pressed and the Market trigger shows the chosen value.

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
- [ToolbarGroup](../25-toolbar-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
