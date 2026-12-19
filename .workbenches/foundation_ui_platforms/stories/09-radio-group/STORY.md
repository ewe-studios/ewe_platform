# Radio Group

## Context

I use Radio Group in an application to replace one selection within a group.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Radio Group to replace one selection within a group.

## Owner's outcome

I can replace one selection within a group on each supported device.

<!-- story-kit-preview-start -->
[![radio group in the Kit gallery, 55-radio with light theme](../../design/explorer-review/reference/light/55-radio.jpg)](../../design/explorer-review/reference/light/55-radio.jpg)

radio group in the Kit gallery, 55-radio with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Radio Group control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Standard is selected and Express is enabled.
2. I select Express.
3. I observe that Express becomes the sole selected delivery option.

#### Activities

- I select Express.
- I confirm that Express becomes the sole selected delivery option.

### Example 2

#### Narratives

1. The Delivery and Billing examples have selected options.
2. I change the delivery selection.
3. I observe that only the Delivery selection changes.

#### Activities

- I change the delivery selection.
- I confirm that only the Delivery selection changes.

## Entities and aggregates

- RadioGroup holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that only the Delivery selection changes.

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

- [Related gallery story](../08-radio/STORY.md)
