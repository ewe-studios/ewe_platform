# Select

## Context

I use Select in an application to choose a value from a predefined list.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Select to choose a value from a predefined list.

## Owner's outcome

I can choose a value from a predefined list on each supported device.

## Start

I open the application and find the Select control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. the open Language fixture offers French and shows English as selected.
2. I confirm French.
3. I observe that the stored value becomes French and the list closes.

#### Activities

- I confirm French.
- I confirm that the stored value becomes French and the list closes.

### Example 2

#### Narratives

1. The Language example is open with a current choice.
2. I confirm a different language.
3. I observe that the popup closes and the trigger shows the confirmed choice.

#### Activities

- I confirm a different language.
- I confirm that the popup closes and the trigger shows the confirmed choice.

## Entities and aggregates

- Select holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the popup closes and the trigger shows the confirmed choice.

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

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
