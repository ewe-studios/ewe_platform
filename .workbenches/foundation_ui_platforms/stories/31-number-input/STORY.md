# NumberInput

## Context

I use NumberInput to adjust a quantity within its allowed range. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me adjust a quantity within its allowed range.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can adjust a quantity within its allowed range and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, Disabled, Suffix, Range, Number format, Custom style](../../design/explorer-review/reference/light/49-numberinput.jpg)](../../design/explorer-review/reference/light/49-numberinput.jpg)

Light theme. Default, Disabled, Suffix, Range, Number format, Custom style. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the NumberInput example or its shared host in the gallery.

## Behaviours

- Clamp the step at the upper bound.
- Show an unavailable increment.
- Exercise the range example.

## Examples

### Example Clamp the step at the upper bound

I request one increment. The value is 10 and exactly one change is recorded.

#### Narratives

1. A unit step field has value 9 and maximum 10.
2. I request one increment.
3. The value is 10 and exactly one change is recorded.

#### Activities

- Clamp the step at the upper bound.

### Example Show an unavailable increment

I look at the step buttons. The increment button appears disabled and decrement stays available.

#### Narratives

1. The quantity is at its maximum.
2. I look at the step buttons.
3. The increment button appears disabled and decrement stays available.

#### Activities

- Show an unavailable increment.

### Example Exercise the range example

I click its increment control. The field stays at 10 and emits no value change.

#### Narratives

1. the Range field is at its upper bound of 10.
2. I click its increment control.
3. The field stays at 10 and emits no value change.

#### Activities

- Exercise the range example.

## Entities and aggregates

Numeric value, step, and maximum. The gallery connects these entities in the example.

## End

I can check that the field stays at 10 and emits no value change.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check that the numbered story has all required records. |

- [Base behavior](features/01-base.md) and its [proposed plan](plans/01-base.md).
- [Themed component](features/02-styled-component.md) and its [proposed plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and its [proposed plan](plans/03-story.md).
- [Source evidence and reference images](research/01-source.md).

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The base feature owns observed state and effects. The themed feature owns presentation. The gallery feature owns the example and its acceptance check.

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery examples

I open [six examples](features/03-story.md#scenarios) in Local and signed Server modes.
I read the [section descriptions and controls](checks/04-acceptance/visuals.md) in order.

1. I type 8 in Default. I can step to 9 or 7.
2. I try to replace Disabled with 42. It keeps 100.
3. I enter digits in Suffix. Info leaves them unchanged and opens no help. Minus stops at zero.
4. I lower Range from 10 to 9 and from 1 to 0. Each limit blocks only the outward step.
5. I increase Number format by 100. I read 1,334.56.
6. I step through 0.9, 1.0 and 1.5 in both directions. The step changes at one.
