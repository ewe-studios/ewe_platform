# Switch

## Context

I use Switch in an application to turn a setting on or off.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Switch to turn a setting on or off.

## Owner's outcome

I can turn a setting on or off on each supported device.

## Start

I open the application and find the Switch control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. A labeled switch is off and enabled.
2. I activate it once.
3. I observe that the setting changes to on and emits one change.

#### Activities

- I activate it once.
- I confirm that the setting changes to on and emits one change.

### Example 2

#### Narratives

1. A switch is disabled and off.
2. I click its label.
3. I observe that the switch stays off and emits no change.

#### Activities

- I click its label.
- I confirm that the switch stays off and emits no change.

## Entities and aggregates

- Switch holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the switch stays off and emits no change.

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
