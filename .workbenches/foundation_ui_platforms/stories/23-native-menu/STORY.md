# Native Menu

## Context

I use Native Menu in an application to use a menu supplied by the host.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Native Menu to use a menu supplied by the host.

## Owner's outcome

I can use a menu supplied by the host on each supported device.

## Start

I open the application and find the Native Menu control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. A supported host receives a menu with one enabled item.
2. I select that item.
3. I observe that the application receives the matching item action once.

#### Activities

- I select that item.
- I confirm that the application receives the matching item action once.

### Example 2

#### Narratives

1. The Native Menu panel is open on a supported host.
2. I choose an enabled item from Open Menu.
3. I observe that the story reports the matching menu click.

#### Activities

- I choose an enabled item from Open Menu.
- I confirm that the story reports the matching menu click.

## Entities and aggregates

- NativeMenu holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the story reports the matching menu click.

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
