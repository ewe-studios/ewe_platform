# Toggle

## Context

I use Toggle in an application to turn a pressed option on or off.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Toggle to turn a pressed option on or off.

## Owner's outcome

I can turn a pressed option on or off on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Variants, Group, Single selection](../../design/explorer-review/reference/light/80-toggle.jpg)](../../design/explorer-review/reference/light/80-toggle.jpg)

Light theme. Default, Variants, Group, Single selection. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Toggle control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Preview is pressed and Favorite is off.
2. I activate Favorite.
3. I observe that Favorite becomes pressed and Preview stays pressed.

#### Activities

- I activate Favorite.
- I confirm that Favorite becomes pressed and Preview stays pressed.

### Example 2

#### Narratives

1. The gallery is showing Preview pressed.
2. I clear Preview and open the detail panel.
3. I observe that Preview reads clear in the detail panel.

#### Activities

- I clear Preview and open the detail panel.
- I confirm that Preview reads clear in the detail panel.

## Entities and aggregates

- Toggle holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Preview reads clear in the detail panel.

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
- [ToggleGroup](../06-toggle-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery examples

I start with Preview and Week pressed. I can change the star and six variant icons independently.
I can combine Bold, Italic and Code. I can choose or clear one period and one density independently.
The Size menu changes all controls without changing my choices.
See [all 18 cases](features/03-story.md#scenarios) and [the four Kit sections](checks/04-acceptance/visuals.md).
