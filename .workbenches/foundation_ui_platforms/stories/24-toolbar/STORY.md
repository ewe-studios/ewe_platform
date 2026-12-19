# Toolbar

## Context

I use editing commands and pickers without leaving the keyboard.
The gallery shows two examples, Default and Mixed controls. Each example has one row.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I can change formatting without losing my font, market, order status or query.

## Owner's outcome

I can use editing commands and pickers in one row on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Mixed controls](../../design/explorer-review/reference/light/81-toolbar.jpg)](../../design/explorer-review/reference/light/81-toolbar.jpg)

Light theme. Default, Mixed controls. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Toolbar control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. I clear the initially pressed B. The font picker shows Inter.
2. I activate Bold.
3. I observe that Bold becomes pressed and the font stays selected.

#### Activities

- I activate Bold.
- I confirm that Bold becomes pressed and the font stays selected.

### Example 2

#### Narratives

1. Bold is pressed and the Market list is open.
2. I choose Hong Kong.
3. I observe that Bold stays pressed and the Market trigger shows Hong Kong.

#### Activities

- I choose Hong Kong.
- I confirm that Bold stays pressed and the Market trigger shows Hong Kong.

## Entities and aggregates

- Toolbar holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Bold stays pressed and the Market trigger shows Hong Kong.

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
- [ToolbarGroup](../25-toolbar-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
