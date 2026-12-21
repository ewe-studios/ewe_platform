# Radio

## Context

I choose how to receive my order and how often to pay.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Radio to identify and select a radio option.

## Owner's outcome

I can change either choice without losing the other. I can see why pickup is unavailable.

<!-- story-kit-preview-start -->
[![Light theme. Delivery, Billing cycle](../../design/explorer-review/reference/light/55-radio.jpg)](../../design/explorer-review/reference/light/55-radio.jpg)

Light theme. Delivery, Billing cycle. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Radio. The Medium example selects Standard delivery and Yearly.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. I choose Express delivery. Standard delivery becomes clear and remains enabled.
2. I select Standard through its label.
3. I observe that Standard becomes checked once.

#### Activities

- I select Standard through its label.
- I confirm that Standard becomes checked once.

### Example 2

#### Narratives

1. I select Express delivery and Monthly.
2. I activate Store pickup.
3. I observe that the current delivery selection stays selected.

#### Activities

- I activate Store pickup.
- I confirm that the current delivery selection stays selected.

### Example 3

#### Narratives

1. The size menu marks Small. Express delivery and Monthly are checked.
2. I choose Medium.
3. The menu closes. All six circles measure 16 pixels across. Express delivery and Monthly stay checked.

#### Activities

- I compare the two groups with the [Kit image and measurements](checks/04-acceptance/visuals.md).
- I repeat the [nine cases](features/03-story.md#scenarios) locally and through the signed server.

## Entities and aggregates

- Radio holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see Express delivery and Monthly after I try Store pickup. Both choices stay selected when I change size.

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
