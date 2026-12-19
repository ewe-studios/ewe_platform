# Calendar

## Context

I use Calendar to select an available calendar day. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me select an available calendar day.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I can select an available calendar day and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Single month, Multiple months, Disabled dates](../../design/explorer-review/reference/light/11-calendar.jpg)](../../design/explorer-review/reference/light/11-calendar.jpg)

Light theme. Single month, Multiple months, Disabled dates. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Calendar example in the gallery.

## Behaviours

- Reject disabled weekdays.
- Show the accepted date in its month.
- Navigate the three-month calendar.

## Examples

### Example Reject disabled weekdays

I try to select Saturday 19 December. Tuesday stays selected and no change is emitted.

#### Narratives

1. Tuesday 15 December 2026 is selected and Sundays, Wednesdays and Saturdays are disabled.
2. I try to select Saturday 19 December.
3. Tuesday stays selected and no change is emitted.

#### Activities

- Reject disabled weekdays.

### Example Show the accepted date in its month

I select 15 December. Only 15 December uses the selected style and 16 December keeps the today marker.

#### Narratives

1. Single month shows December 2026 and today is 16 December.
2. I select 15 December.
3. Only 15 December uses the selected style and 16 December keeps the today marker.

#### Activities

- Show the accepted date in its month.

### Example Navigate the three-month calendar

I scroll horizontally to February 2027. February 2027 fits inside the viewport and the other examples keep their positions.

#### Narratives

1. The Multiple months example starts at December 2026 and clips February 2027.
2. I scroll horizontally to February 2027.
3. February 2027 fits inside the viewport and the other examples keep their positions.

#### Activities

- Navigate the three-month calendar.

## Entities and aggregates

Visible month, selected date, and disabled-date rule. The gallery connects these entities in the example.

## End

I can check that February 2027 fits inside the viewport and the other examples keep their positions.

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
