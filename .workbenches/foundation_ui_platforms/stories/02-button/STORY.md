# Button

## Context

I use Button in an application to save a change once.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Button to save a change once.

## Owner's outcome

I can save a change once on each supported device.

## Start

I open the application and find the Button control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Save already accepted one activation and is still busy.
2. I attempt to activate Save again.
3. I observe that the action count is one and the second activation is rejected.

#### Activities

- I attempt to activate Save again.
- I confirm that the action count is one and the second activation is rejected.

### Example 2

#### Narratives

1. The save sample shows a loading indicator after the first activation.
2. I attempt a second activation while Save loads.
3. I observe that the gallery records one accepted Save action and shows its completion.

#### Activities

- I attempt a second activation while Save loads.
- I confirm that the gallery records one accepted Save action and shows its completion.

## Entities and aggregates

- Button holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the gallery records one accepted Save action and shows its completion.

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
- [ButtonGroup](../03-button-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
