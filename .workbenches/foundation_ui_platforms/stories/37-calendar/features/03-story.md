# Calendar · Gallery story

<!-- kit-reference-start -->
## Kit reference for Calendar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/calendar_story.rs`.

Page title — **Calendar**

Page description — “A calendar to select a date or date range.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Single month | Single-date selection. |
| Multiple months | Three months shown together. |
| Disabled dates | Recurring unavailable weekdays. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/11-calendar.jpg](../../../design/explorer-review/reference/light/11-calendar.jpg) | 1141 × 1399 | 203, 488, 576, 907, 995, 1280 |
| [dark/11-calendar.jpg](../../../design/explorer-review/reference/dark/11-calendar.jpg) | 1141 × 1399 | 203, 488, 576, 907, 995, 1280 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 11-calendar](../../../design/explorer-review/reference/light/11-calendar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Calendar | 272 | 61 | 98 | 18 |
| A calendar to select a date or date range. | 272 | 100 | 297 | 15 |
| Single month | 272 | 156 | 93 | 15 |
| Single-date selection. | 272 | 179 | 118 | 11 |
| Multiple months | 272 | 529 | 115 | 15 |
| Three months shown together. | 272 | 552 | 169 | 11 |
| Disabled dates | 272 | 948 | 106 | 12 |
| Recurring unavailable weekdays. | 272 | 971 | 178 | 11 |

[Dark · 11-calendar](../../../design/explorer-review/reference/dark/11-calendar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Calendar | 272 | 61 | 98 | 18 |
| A calendar to select a date or date range. | 272 | 100 | 293 | 15 |
| Single month | 272 | 156 | 93 | 15 |
| Single-date selection. | 272 | 179 | 118 | 11 |
| Multiple months | 272 | 529 | 115 | 15 |
| Three months shown together. | 272 | 552 | 169 | 11 |
| Disabled dates | 272 | 948 | 106 | 12 |
| Recurring unavailable weekdays. | 272 | 971 | 178 | 11 |

</details>

### Keep month selections independent

The wide calendar shows three consecutive months in one horizontal strip. Allow horizontal scrolling when space runs out.
The third calendar blocks weekday positions 0, 3 and 6 in the Sunday-first week.

```gherkin
Scenario: Keep month selections independent
  Given I select an available date in Single month
  When I select a different date in Multiple months
  Then the first selection remains visible in Single month
  And the wide calendar shows the second selection
```

### Pointer and keyboard behavior

Left and Right move one day. Up and Down move seven days. Home and End move to the first and last day of the week.
Page Up and Page Down move one month. Hold Shift with either key to move a year. Enter or Space selects the focused available date.

### Open Calendar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/11-calendar.jpg)

The desktop sidebar places **Calendar** at position 11, counting Introduction as the first page.
Searching for `calendar` leaves only **Calendar**. Keep the heading and status name equal to the selected row.

### Symbols by state

The calendar uses [ChevronLeft](../../../design/kit-icons/chevron-left.svg) and [ChevronRight](../../../design/kit-icons/chevron-right.svg) for month navigation. Reverse the directions in right-to-left layouts.
The date picker trigger uses [Calendar](../../../design/kit-icons/calendar.svg).

Kit source under `crates/component/src` — `time/calendar.rs`, `time/date_picker.rs`.
<!-- kit-reference-end -->

## Context

The Kit registers [CalendarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L77) for Calendar. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Calendar Gallery story

  Rule: The user can navigate the three-month calendar

    Scenario: Navigate the three-month calendar
      Given the Multiple months example starts at December 2026 and clips February 2027
      When I scroll horizontally to February 2027
      Then February 2027 fits inside the viewport and the other examples keep their positions
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Navigate the three-month calendar | February 2027 fits inside the viewport and the other examples keep their positions. |

## Scope

Own the example setup and observation needed to navigate the three-month calendar. The base and themed features own reusable behavior.

## Laws

L1. Selecting a day in one example preserves the others.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Calendar navigation | Place ChevronLeft and ChevronRight on the month navigation controls. Reverse them for right-to-left layout. Preserve disabled dates separately from navigation. |

### Light · Single month, Multiple months, Disabled dates

[![Light · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/light/11-calendar.jpg)](../../../design/explorer-review/reference/light/11-calendar.jpg)

### Dark · Single month, Multiple months, Disabled dates

[![Dark · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/dark/11-calendar.jpg)](../../../design/explorer-review/reference/dark/11-calendar.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [39 examples](../checks/04-acceptance/gallery.feature) and [measured visual checks](../checks/04-acceptance/visuals.md).
Run each case in Local and signed in-process Server modes. Verification remains open.
The earlier four-section results use a different fixture.

| Order | Heading | Description | Initial months |
| --- | --- | --- | --- |
| 1 | Single month | Single-date selection. | December 2026 |
| 2 | Multiple months | Three months shown together. | December 2026, January 2027, February 2027 |
| 3 | Disabled dates | Recurring unavailable weekdays. | December 2026 |
