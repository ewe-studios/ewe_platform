# Stepper

## Context

I use Stepper in an application to track progress through ordered steps.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Stepper to track progress through ordered steps.

## Owner's outcome

I can track progress through ordered steps on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center](../../design/explorer-review/reference/light/72-stepper.jpg)](../../design/explorer-review/reference/light/72-stepper.jpg)

Light theme. Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Stepper control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Step two is active and step three permits selection.
2. I activate step three.
3. I observe that step three becomes active and reports zero-based index 2.

#### Activities

- I activate step three.
- I confirm that step three becomes active and reports zero-based index 2.

### Example 2

#### Narratives

1. The interactive example shows step two as current.
2. I select Step 3.
3. I observe that the active marker moves to step three and prior steps show their completion state.

#### Activities

- I select Step 3.
- I confirm that the active marker moves to step three and prior steps show their completion state.

## Entities and aggregates

- Stepper holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the active marker moves to step three and prior steps show their completion state.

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

## Gallery outcomes

I start with Step 2, Order Details, Step 3 and Step 1 in four independent groups.
I choose Shipping, vertical Step 4 or centered Step 3. Only that group changes.
I change size and keep all choices. I use Options to disable all groups.
I cannot select Finish until I enable them again.

[Ten examples](features/03-story.md#scenarios) · [Visual checks](checks/04-acceptance/visuals.md)
