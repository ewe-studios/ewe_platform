# Radio

## Context

I use Radio in an application to identify and select a radio option.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Radio to identify and select a radio option.

## Owner's outcome

I can identify and select a radio option on each supported device.

## Start

I open the application and find the Radio control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Standard is clear and enabled.
2. I select Standard through its label.
3. I observe that Standard becomes checked once.

#### Activities

- I select Standard through its label.
- I confirm that Standard becomes checked once.

### Example 2

#### Narratives

1. The delivery sample is open.
2. I activate Store pickup.
3. I observe that the current delivery selection stays selected.

#### Activities

- I activate Store pickup.
- I confirm that the current delivery selection stays selected.

## Entities and aggregates

- Radio holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the current delivery selection stays selected.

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
- [RadioGroup](../09-radio-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
