# Calendar · Gallery story

## Context

The Kit registers [CalendarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L77) for Calendar. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Calendar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Calendar samples keep independent month selections](#scenario-reference-1).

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

### Live Kit observation on Mac

The Mac shows December 2026 on 16 December. The example uses the current date.
The first frame spans x=574–821 and y=220–471. Arrows sit near x=603 and 793 at y=249.
Sunday starts each week. Day centers start at (603,315). Both axes advance by 32 pixels.
November 29 and 30 precede December 1. January 1 and 2 follow December 31. Adjacent months use muted text.
December 16 has a pale square at (699,379).

The wider frame spans x=326–1069 and y=593–890. December, January and February share one pair of arrows.
Each month shows its year on the next line. The years read 2026, 2027 and 2027.
January has six rows. Its first row sits at y=702. The two five-row neighbors start at y=718.
Center the shorter months vertically. Keep the weekday columns 32 pixels apart.
The disabled example dims Sunday, Wednesday and Saturday. The current Wednesday keeps its pale background.


### Move through an unavailable weekday

The live light Mac window measures 953 × 1038 pixels on 16 December 2026.
At the bottom of the page, Disabled dates occupies x 480–727 and y 700–951.
The seven day centers run from x 509 to 701 in 32-pixel steps. The five date rows start at center y 795.
Sundays, Wednesdays and Saturdays use muted numerals. The pale mark for today can appear on a disabled date.

[See the scenarios for Unavailable dates preserve the last valid calendar selection](#scenario-reference-2).

In Multiple months, December 2026, January 2027 and February 2027 have five, six and five week rows respectively.
January starts its weekday labels 16 pixels higher than December. Keep 32 pixels between date centers.
The narrow window clips the right side of February. Use the wider reference to read the complete third month.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Calendar in the component gallery

  Rule: Single month shows December 2026

    Scenario: Open Calendar
      Given today is Wednesday December 16, 2026
      When I open Calendar
      Then Single month shows December 2026
      And Multiple months shows December 2026, January 2027 and February 2027 in order
      And Disabled dates shows a separate December grid

  Rule: Only the chosen day becomes selected in that example

    Scenario: Select December 15 in Single month
      Given December 2026 is visible
      When I select December 15 in Single month
      Then only the chosen day becomes selected in that example

  Rule: January 2027 appears and the other examples retain their month headings

    Scenario: Choose next month
      Given Single month shows December 2026
      When I choose next month
      Then January 2027 appears and the other examples retain their month headings

  Rule: December 2026 returns

    Scenario: Choose previous month
      Given Single month shows January 2027
      When I choose previous month
      Then December 2026 returns

  Rule: The day accepts selection

    Scenario: Select Tuesday December 15
      Given the disabled example shows December 2026
      When I select Tuesday December 15
      Then the day accepts selection

  Rule: Choose Wednesday December 16. December 15 stays selected and the blocked day rejects keyboard focus and activation

    Scenario: Choose Wednesday December 16
      Given December 15 is selected in Disabled dates
      When I choose Wednesday December 16
      Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Rule: Choose Saturday December 19. December 15 stays selected and the blocked day rejects keyboard focus and activation

    Scenario: Choose Saturday December 19
      Given December 15 is selected in Disabled dates
      When I choose Saturday December 19
      Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Rule: Choose Sunday December 20. December 15 stays selected and the blocked day rejects keyboard focus and activation

    Scenario: Choose Sunday December 20
      Given December 15 is selected in Disabled dates
      When I choose Sunday December 20
      Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Rule: The leap day becomes selected and the grid keeps its weekday alignment

    Scenario: Select February 29
      Given February 2028 is visible
      When I select February 29
      Then the leap day becomes selected and the grid keeps its weekday alignment

  Rule: Sunday November 29 and Monday November 30 precede Tuesday December 1

    Scenario: Inspect the first week in Single month
      Given today is December 16, 2026
      When I inspect the first week in Single month
      Then Sunday November 29 and Monday November 30 precede Tuesday December 1
      And December 16 has the today treatment

  Rule: Only December 15 has the selection treatment and December 16 still identifies today

    Scenario: Compare the adjacent days
      Given December 15 is selected and today is December 16
      When I compare the adjacent days
      Then only December 15 has the selection treatment and December 16 still identifies today

  Rule: January, February and March 2027 replace the three headings in order

    Scenario: Advance the three-month view
      Given the three months start at December 2026
      When I advance the three-month view
      Then January, February and March 2027 replace the three headings in order
      And Single month and Disabled dates stay in December 2026

  Rule: The February 2027 grid becomes readable without moving the other examples

    Scenario: Scroll the three-month example horizontally
      Given the viewport clips the last month
      When I scroll the three-month example horizontally
      Then the February 2027 grid becomes readable without moving the other examples

  Rule: January through December appear in three columns with only December active

    Scenario: Open the month heading
      Given December 2026 is visible
      When I open the month heading
      Then January through December appear in three columns with only December active
      And both paging arrows reject focus and activation

  Rule: February 2026 returns to the day grid without changing the other calendars

    Scenario: Choose February
      Given the month choices for 2026 are open
      When I choose February
      Then February 2026 returns to the day grid without changing the other calendars

  Rule: Twenty years from 2016 through 2035 appear in five columns with only 2026 active

    Scenario: Open the year heading
      Given December 2026 is visible
      When I open the year heading
      Then twenty years from 2016 through 2035 appear in five columns with only 2026 active

  Rule: The calendar shows December 2028 without changing the other two calendars

    Scenario: Choose 2028
      Given the year list includes 2028
      When I choose 2028
      Then the calendar shows December 2028 without changing the other two calendars

  Rule: Tuesday February 29 follows Monday February 28 and precedes Wednesday March 1

    Scenario: Inspect the final week
      Given the February 2028 grid is visible
      When I inspect the final week
      Then Tuesday February 29 follows Monday February 28 and precedes Wednesday March 1

  Rule: Read the Calendar page description. It reads "A calendar to select a date or date range."

    Scenario: Read the Calendar page description
      Given Calendar is open in English on December 16, 2026
      When I read the page description
      Then it reads "A calendar to select a date or date range."

  Rule: Single month precedes Multiple months and Disabled dates follows both

    Scenario: Compare section order and alignment
      Given Calendar is open in English on December 16, 2026
      When I follow the three sections below the page description
      Then Single month precedes Multiple months and Disabled dates follows both
      And each heading, description and frame shares a left edge and appears in that order

  Rule: Measure Single month. The frame is 286 pixels high and the day spacing is 32 pixels on both axes

    Scenario: Measure Single month
      Given Calendar is open in English on December 16, 2026
      When I compare the first two weeks of Single month
      Then the frame is 286 pixels high and the day spacing is 32 pixels on both axes
      And December 1 sits 32 pixels left of center and 112 pixels below the frame top

  Rule: The frame is 332 pixels high and December uses 32 pixels on both axes

    Scenario: Measure Multiple months
      Given Calendar is open in English on December 16, 2026
      When I compare the three grids
      Then the frame is 332 pixels high and December uses 32 pixels on both axes
      And January 1 sits 16 pixels above December 1 and February 1
      And January 1 sits 64 pixels right of center and February 1 sits 448 pixels right of December 1

  Rule: Measure Disabled dates. The frame is 286 pixels high and the day spacing is 32 pixels on both axes

    Scenario: Measure Disabled dates
      Given Calendar is open in English on December 16, 2026
      When I compare the first two weeks of Disabled dates
      Then the frame is 286 pixels high and the day spacing is 32 pixels on both axes
      And December 1 sits 32 pixels left of center and 112 pixels below the frame top

  Rule: Each grid group has one centered 16-pixel ChevronLeft and one centered 16-pixel ChevronRight in English

    Scenario: Compare navigation icons
      Given Calendar is open in English on December 16, 2026
      When I inspect the navigation controls in each section
      Then each grid group has one centered 16-pixel ChevronLeft and one centered 16-pixel ChevronRight in English
      And the arrows sit 95 pixels from center in single grids and 343 pixels from center in Multiple months

  Rule: No fourth example, reset button or example chooser appears

    Scenario: Exclude extra Calendar controls
      Given Calendar is open in English on December 16, 2026
      When I inspect the controls outside the grids
      Then no fourth example, reset button or example chooser appears

  Rule: The page title reads "Calendar"

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then the page title reads "Calendar"
      And each heading has this text
        | Heading | Description |
        | Single month | Single-date selection. |
        | Multiple months | Three months shown together. |
        | Disabled dates | Recurring unavailable weekdays. |

  Rule: Today stands out without a selected date in any grid

    Scenario: Check all three initial grids
      Given the reference day is December 16, 2026
      When I check all three initial grids
      Then today stands out without a selected date in any grid

  Rule: Focus reaches Wednesday December 16 without selecting it

    Scenario: Move right one day
      Given Tuesday December 15 has keyboard focus
      When I move right one day
      Then focus reaches Wednesday December 16 without selecting it

  Rule: Focus reaches Tuesday December 22

    Scenario: Move down one week
      Given Tuesday December 15 has keyboard focus
      When I move down one week
      Then focus reaches Tuesday December 22

  Rule: Focus returns to Tuesday December 15

    Scenario: Move up one week
      Given Tuesday December 22 has keyboard focus
      When I move up one week
      Then focus returns to Tuesday December 15

  Rule: The selected date becomes December 15 and the other examples retain their values

    Scenario: Press Space on December 15
      Given December 15 has keyboard focus
      When I press Space on December 15
      Then the selected date becomes December 15 and the other examples retain their values

  Rule: Check unselected today in light mode. December 16 uses the accent fill and text without selection

    Scenario: Check unselected today in light mode
      Given today is December 16, 2026 in the light theme
      When I inspect December 16 in Single month
      Then December 16 uses the accent fill and text without selection

  Rule: Select today in light mode. December 16 alone uses primary fill and text instead of the accent

    Scenario: Select today in light mode
      Given today is December 16, 2026 in the light theme
      When I select December 16 in Single month
      Then December 16 alone uses primary fill and text instead of the accent

  Rule: Select yesterday in light mode. December 15 uses primary fill and text and December 16 keeps the accent

    Scenario: Select yesterday in light mode
      Given today is December 16, 2026 in the light theme
      When I select December 15 in Single month
      Then December 15 uses primary fill and text and December 16 keeps the accent

  Rule: Check disabled today in light mode. December 16 remains unselected with half-opacity accent fill and accent text

    Scenario: Check disabled today in light mode
      Given today is December 16, 2026 in the light theme
      When I inspect December 16 in Disabled dates
      Then December 16 remains unselected with half-opacity accent fill and accent text

  Rule: Check unselected today in dark mode. December 16 uses the accent fill and text without selection

    Scenario: Check unselected today in dark mode
      Given today is December 16, 2026 in the dark theme
      When I inspect December 16 in Single month
      Then December 16 uses the accent fill and text without selection

  Rule: Select today in dark mode. December 16 alone uses primary fill and text instead of the accent

    Scenario: Select today in dark mode
      Given today is December 16, 2026 in the dark theme
      When I select December 16 in Single month
      Then December 16 alone uses primary fill and text instead of the accent

  Rule: Select yesterday in dark mode. December 15 uses primary fill and text and December 16 keeps the accent

    Scenario: Select yesterday in dark mode
      Given today is December 16, 2026 in the dark theme
      When I select December 15 in Single month
      Then December 15 uses primary fill and text and December 16 keeps the accent

  Rule: Check disabled today in dark mode. December 16 remains unselected with half-opacity accent fill and accent text

    Scenario: Check disabled today in dark mode
      Given today is December 16, 2026 in the dark theme
      When I inspect December 16 in Disabled dates
      Then December 16 remains unselected with half-opacity accent fill and accent text
```

<!-- gallery-cases-end -->

```gherkin
Feature: Calendar Gallery story

  Rule: The user can navigate the three-month calendar

    Scenario: Navigate the three-month calendar
      Given the Multiple months example starts at December 2026 and clips February 2027
      When I scroll horizontally to February 2027
      Then February 2027 fits inside the viewport and the other examples keep their positions
```

<a id="scenario-reference-1"></a>

### Kit reference – Calendar samples keep independent month selections

```gherkin
Rule: Calendar samples keep independent month selections
Scenario: Keep month selections independent
  Given I select an available date in Single month
  When I select a different date in Multiple months
  Then the first selection remains visible in Single month
  And the wide calendar shows the second selection
```

<a id="scenario-reference-2"></a>

### Kit reference – Unavailable dates preserve the last valid calendar selection

```gherkin
Rule: Unavailable dates preserve the last valid calendar selection
Scenario: Keep Tuesday selected across an unavailable Wednesday
  Given I select Tuesday 15 December in Disabled dates
  And I move right once to Wednesday 16 December
  When I press Enter
  Then Tuesday retains its dark rounded square and light numeral
  And Wednesday remains unavailable
  And the December grid above keeps its own pale mark on 16

Scenario: Continue from the unavailable date
  Given Wednesday 16 December has keyboard focus and Tuesday 15 December remains selected
  And I move right once
  When I press Space
  Then Thursday 17 December has the dark square centered at (637, 859)
  And Tuesday loses its selection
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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

Use the [39 examples](#scenarios) and [measured visual checks](../checks/04-acceptance/visuals.md).
Run each case in Local and signed in-process Server modes. Verification remains open.
The earlier four-section results use a different fixture.

| Order | Heading | Description | Initial months |
| --- | --- | --- | --- |
| 1 | Single month | Single-date selection. | December 2026 |
| 2 | Multiple months | Three months shown together. | December 2026, January 2027, February 2027 |
| 3 | Disabled dates | Recurring unavailable weekdays. | December 2026 |
