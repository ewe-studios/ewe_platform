# DatePicker

## Context

I use DatePicker to choose and confirm a date range. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me choose and confirm a date range.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can choose and confirm a date range and verify the result in the component gallery.

## Start

I open the DatePicker example or its shared host in the gallery.

## Behaviours

- Complete an initially empty range.
- Show incomplete selection.
- Confirm a corrected range.

## Examples

### Example Complete an initially empty range

I choose 3 March as the end date. The draft contains both endpoints in date order.

#### Narratives

1. The draft has the start date 29 February 2028.
2. I choose 3 March as the end date.
3. The draft contains both endpoints in date order.

#### Activities

- Complete an initially empty range.

### Example Show incomplete selection

I inspect the calendar footer. The first date is marked and Confirm is unavailable.

#### Narratives

1. The range draft contains only 29 February 2028.
2. I inspect the calendar footer.
3. The first date is marked and Confirm is unavailable.

#### Activities

- Show incomplete selection.

### Example Confirm a corrected range

I activate Confirm. The picker closes and the field displays both dates.

#### Narratives

1. The Empty range draft runs from 29 February to 3 March 2028.
2. I activate Confirm.
3. The picker closes and the field displays both dates.

#### Activities

- Confirm a corrected range.

## Entities and aggregates

Range draft, accepted range, and endpoint. The gallery connects these entities in the example.

## End

I can check that the picker closes and the field displays both dates.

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
