# Calendar

## Context

I use Calendar to select an available calendar day. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me select an available calendar day.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can select an available calendar day and verify the result in the component gallery.

## Start

I open the Calendar example or its shared host in the gallery.

## Behaviours

- Reject disabled weekdays.
- Show the accepted date in its month.
- Navigate the three-month calendar.

## Examples

### Example Reject disabled weekdays

I try to select Saturday. Friday stays selected and no change is emitted.

#### Narratives

1. Friday is selected and Saturday and Sunday are disabled.
2. I try to select Saturday.
3. Friday stays selected and no change is emitted.

#### Activities

- Reject disabled weekdays.

### Example Show the accepted date in its month

I select 4 March. Only 4 March uses the selected style.

#### Narratives

1. A two-month calendar shows February and March.
2. I select 4 March.
3. Only 4 March uses the selected style.

#### Activities

- Show the accepted date in its month.

### Example Navigate the three-month calendar

I select the first available day in April. The selected day is shown in April and other examples keep their own selections.

#### Narratives

1. The Multiple months example has scrolled from February to April.
2. I select the first available day in April.
3. The selected day is shown in April and other examples keep their own selections.

#### Activities

- Navigate the three-month calendar.

## Entities and aggregates

Visible month, selected date, and disabled-date rule. The gallery connects these entities in the example.

## End

I can check that the selected day is shown in April and other examples keep their own selections.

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
