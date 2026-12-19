# Dropdown Button

## Context

I use Dropdown Button in an application to choose between a primary action and alternate commands.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Dropdown Button to choose between a primary action and alternate commands.

## Owner's outcome

I can choose between a primary action and alternate commands on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Last action, Basic split, Inner button options, Inherited styling](../../design/explorer-review/reference/light/26-dropdownbutton.jpg)](../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Light theme. Last action, Basic split, Inner button options, Inherited styling. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Dropdown Button control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Export offers a primary action and an arrow.
2. I activate only the arrow.
3. I observe that the alternatives open and no primary Export action fires.

#### Activities

- I activate only the arrow.
- I confirm that the alternatives open and no primary Export action fires.

### Example 2

#### Narratives

1. The Export alternatives are open.
2. I press Escape.
3. I observe that the alternatives close and the last action display stays unchanged.

#### Activities

- I press Escape.
- I confirm that the alternatives close and the last action display stays unchanged.

## Entities and aggregates

- DropdownButton holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the alternatives close and the last action display stays unchanged.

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

I start with Size set to Medium and Last action set to Nothing yet.
I use Export, Save or Open latest directly. Each arrow offers two commands.
I change appearance without losing the last result.
I can cancel a menu without running either command.

Use the [26 examples](features/03-story.md#scenarios) and [measured Kit layout](checks/04-acceptance/visuals.md) in Local and signed Server modes.
