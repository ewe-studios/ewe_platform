# TimeField

## Context

I use TimeField to edit a time segment without replacing the whole time. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me edit a time segment without replacing the whole time.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can edit a time segment without replacing the whole time and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, With seconds, 12-hour clock, Disabled, Invalid](../../design/explorer-review/reference/light/79-timefield.jpg)](../../design/explorer-review/reference/light/79-timefield.jpg)

Light theme. Default, With seconds, 12-hour clock, Disabled, Invalid. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open TimeField in Components. I see Default, With seconds, 12-hour clock, Disabled and Invalid in this order.

## Behaviours

- Step the seconds segment.
- Show focus on the active segment.
- Compare seconds and disabled input.

## Examples

### Example Step the seconds segment

I step up once. The time becomes 09:30:01.

#### Narratives

1. The time is 09:30:00 and seconds has focus.
2. I step up once.
3. The time becomes 09:30:01.

#### Activities

- Step the seconds segment.

### Example Show focus on the active segment

I move focus to minutes. The focus highlight moves to minutes and the time stays the same.

#### Narratives

1. The hour segment is focused.
2. I move focus to minutes.
3. The focus highlight moves to minutes and the time stays the same.

#### Activities

- Show focus on the active segment.

### Example Compare seconds and disabled input

I increment the seconds segment. With seconds shows 09:30:01 and Disabled stays at 09:30.

#### Narratives

1. With seconds shows 09:30:00 and Disabled is visible.
2. I increment the seconds segment.
3. With seconds shows 09:30:01 and Disabled stays at 09:30.

#### Activities

- Compare seconds and disabled input.

## Gallery outcomes

I can change Default from 09:30 to 09:31. The report reads `Value: 09:31:00`.
I can type 45 in With seconds without changing that report.
I can switch the period, resize all five fields and edit Invalid while its red border stays visible.
Disabled refuses edits. The [examples](features/03-story.md#scenarios) describe each action in Local and signed Server modes.

## Entities and aggregates

Time value, precision, and active segment. The gallery connects these entities in the example.

## End

I can check that With seconds shows 09:30:01 and Disabled stays at 09:30.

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
