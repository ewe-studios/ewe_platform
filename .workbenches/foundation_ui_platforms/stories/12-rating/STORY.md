# Rating

## Context

I use Rating in an application to set a star rating.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Rating to set a star rating.

## Owner's outcome

I can set a star rating on each supported device.

## Start

I open the application and find the Rating control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. An editable five-star rating is at two.
2. I select its fourth star.
3. I observe that the rating changes to four.

#### Activities

- I select its fourth star.
- I confirm that the rating changes to four.

### Example 2

#### Narratives

1. The read-only example displays two stars.
2. I click its fourth star.
3. I observe that the example still displays two stars.

#### Activities

- I click its fourth star.
- I confirm that the example still displays two stars.

## Entities and aggregates

- Rating holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the example still displays two stars.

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
