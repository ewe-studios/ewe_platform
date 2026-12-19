# Slider

## Context

I use Slider in an application to set a value within a range.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Slider to set a value within a range.

## Owner's outcome

I can set a value within a range on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Range, Reverse, Duration, Color temperature, Color Picker (partial)](../../design/explorer-review/reference/light/68-slider.jpg)](../../design/explorer-review/reference/light/68-slider.jpg)

Light theme. Default, Range, Reverse, Duration, Color temperature, Color Picker (partial). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Slider control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. A slider ranges from 0 to 100 in steps of 10 and is at 90.
2. I request two increases.
3. I observe that the value stops at 100 and emits one change.

#### Activities

- I request two increases.
- I confirm that the value stops at 100 and emits one change.

### Example 2

#### Narratives

1. I open Playback speed at 1.00× and select its minimum of 0.25×.
2. I move the thumb through the quarter points to the maximum.
3. I observe that Speed reads 0.50×, 1.00×, 2.00× and 4.00×.

#### Activities

- I move the thumb through the quarter points to the maximum.
- I confirm that Speed reads 0.50×, 1.00×, 2.00× and 4.00×.

## Entities and aggregates

- Slider holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Speed reads 0.50×, 1.00×, 2.00× and 4.00×.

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

[Visual checks](checks/04-acceptance/visuals.md) cover Options and all eight examples.
The [20 gallery scenarios](features/03-story.md#scenarios) apply to Local and signed Server delivery.
