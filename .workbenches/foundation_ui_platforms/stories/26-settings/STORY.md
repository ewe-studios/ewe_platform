# Settings

## Context

I use Settings in an application to find and adjust an application setting.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Settings to find and adjust an application setting.

## Owner's outcome

I can find and adjust an application setting on each supported device.

## Start

I open the application and find the Settings control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The settings fixture exposes Auto Update in Updates.
2. I request Reveal Auto Update.
3. I observe that Updates becomes current and the Auto Update row receives focus.

#### Activities

- I request Reveal Auto Update.
- I confirm that Updates becomes current and the Auto Update row receives focus.

### Example 2

#### Narratives

1. The Settings panel offers Search update.
2. I activate Search update.
3. I observe that the search field shows update and the visible matches include the Auto Update row.

#### Activities

- I activate Search update.
- I confirm that the search field shows update and the visible matches include the Auto Update row.

## Entities and aggregates

- Settings holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the search field shows update and the visible matches include the Auto Update row.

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
