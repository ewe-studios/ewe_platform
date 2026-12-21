# DatePicker

## Context

I use DatePicker to choose and confirm a date range. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me choose and confirm a date range in the Foundation application fixture.
- Let me choose dates, edit times and complete ranges in the Kit gallery.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can choose and confirm a date range and verify the result in the Foundation application fixture. I can complete a range with the second date in the Kit gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading](../../design/explorer-review/reference/light/21-datepicker.jpg)](../../design/explorer-review/reference/light/21-datepicker.jpg)

Light theme. Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the separate Foundation application fixture or the DatePicker example in the Kit gallery.

## Behaviours

- Complete an initially empty range.
- Show incomplete selection.
- Confirm a corrected range.
- Read all seven sections and eleven fields in [the gallery cases](features/03-story.md#scenarios).
- Choose a preset, clear a value and check the shared report.
- Reject blocked days and years outside the birthday list.

## Examples

The first three examples use the Foundation application fixture.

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

1. The empty range draft runs from 29 February to 3 March 2028.
2. I activate Confirm.
3. The picker closes and the field displays both dates.

#### Activities

- Confirm a corrected range.

### Example Accept the second endpoint in the Kit gallery

1. I open Empty range and choose 29 February 2028.
2. The calendar marks the first date. The field keeps its prompt.
3. I choose 3 March 2028. The picker closes and the field displays both dates.

## Entities and aggregates

Range draft, accepted range, and endpoint. The Foundation fixture connects these entities in the confirmation example.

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

The base feature owns observed state and effects. The themed feature owns presentation. The gallery feature owns both examples and their acceptance checks.

[Kit gallery review](checks/04-acceptance/check.md) and [Foundation confirmation cases](features/01-base.md#scenarios) define the two checks.
