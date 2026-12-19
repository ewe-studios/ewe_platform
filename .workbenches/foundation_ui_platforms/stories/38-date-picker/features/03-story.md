# DatePicker · Gallery story

<!-- kit-reference-start -->
## Kit reference for DatePicker

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/date_picker_story.rs`.

Page title — **DatePicker**

Page description — “A date picker to select a date or date range.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Single-date selection with presets and clear action. |
| Date and time | Edit the time of day below the calendar; changes apply as you make them. |
| Disabled dates | Matchers can block intervals, ranges, or custom dates. |
| Date range | Two months with range presets. |
| Empty range | Empty range with presets. |
| Year range | Custom year range. |
| Custom style | Appearance-free input. |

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
| [light/21-datepicker.jpg](../../../design/explorer-review/reference/light/21-datepicker.jpg) | 1141 × 1399 | 239, 339, 427, 615, 703, 856, 944, 1009, 1097, 1162, 1250, 1315 |
| [light/21-datepicker-page2.jpg](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg) | 1141 × 1399 | 200, 288, 476, 564, 717, 805, 870, 958, 1023, 1111, 1176, 1264, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 21-datepicker](../../../design/explorer-review/reference/light/21-datepicker.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DatePicker | 272 | 61 | 118 | 18 |
| A date picker to select a date or date range. | 272 | 90 | 315 | 32 |
| Default | 272 | 192 | 51 | 12 |
| Single-date selection with presets and clear action. | 272 | 215 | 285 | 11 |
| Date and time | 272 | 380 | 100 | 12 |
| Edit the time of day below the calendar; changes apply as you make them. | 272 | 403 | 413 | 11 |
| With seconds | 570 | 498 | 86 | 11 |
| 12-hour clock | 571 | 542 | 89 | 11 |
| Disabled dates | 272 | 656 | 106 | 12 |
| Matchers can block intervals, ranges, or custom dates. | 272 | 679 | 304 | 11 |
| Date range | 272 | 897 | 78 | 15 |
| Empty range | 272 | 1050 | 90 | 15 |
| Empty range with presets. | 272 | 1073 | 143 | 11 |
| Range mode picker | 570 | 1124 | 123 | 14 |
| Year range | 272 | 1203 | 76 | 15 |
| Custom year range. | 272 | 1226 | 106 | 11 |
| Select birthday | 570 | 1277 | 96 | 13 |

[Light · 21-datepicker-page2](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DatePicker | 272 | 61 | 118 | 18 |
| A date picker to select a date or date range. | 271 | 99 | 316 | 16 |
| Date and time | 272 | 241 | 100 | 12 |
| Edit the time of day below the calendar; changes apply as you make them. | 272 | 264 | 413 | 11 |
| With seconds | 570 | 359 | 86 | 11 |
| 12-hour clock | 571 | 403 | 89 | 11 |
| Disabled dates | 272 | 516 | 106 | 13 |
| Matchers can block intervals, ranges, or custom dates. | 272 | 540 | 308 | 11 |
| Date range | 272 | 758 | 78 | 15 |
| Empty range | 272 | 911 | 90 | 15 |
| Empty range with presets. | 272 | 934 | 146 | 11 |
| Range mode picker | 570 | 985 | 123 | 14 |
| Year range | 272 | 1064 | 76 | 15 |
| Custom year range. | 272 | 1087 | 109 | 11 |
| Select birthday | 570 | 1138 | 96 | 14 |
| Custom style | 272 | 1217 | 93 | 15 |
| Appearance-free input. | 271 | 1240 | 127 | 11 |
| Without appearance | 568 | 1291 | 130 | 14 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `enter` | Confirm | Shared | `component/src/time/date_picker.rs#L32` |
| `escape` | Cancel | Shared | `component/src/time/date_picker.rs#L33` |
| `delete` | Delete | Shared | `component/src/time/date_picker.rs#L34` |
| `backspace` | Delete | Shared | `component/src/time/date_picker.rs#L35` |

### Edit the time without a second confirmation

Yesterday, Last Week and Last Month are single-date shortcuts. The range choices cover the last 7, 14, 30 and 90 days.

```gherkin
Rule: Time edits apply without a second confirmation
Scenario: Edit the time without a second confirmation
  Given a date is selected in With seconds
  When I change the seconds segment
  Then the selected value reflects the new seconds immediately
  And the date remains unchanged
```

### Pointer and keyboard behavior

Inside the calendar, arrows move by day horizontally and by week vertically. Home and End select the focus position within the week.
Page Up and Page Down move by month. Add Shift to move by year. Enter or Space activates the focused day.

### Open DatePicker from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/21-datepicker.jpg)

The desktop sidebar places **DatePicker** at position 21, counting Introduction as the first page.
The filter `picker` returns ColorPicker, DatePicker in that order. Initially it opens ColorPicker.

```gherkin
Rule: The exact DatePicker title opens date and time examples
Scenario: Choose DatePicker among matching titles
  Given the sidebar search contains "picker"
  When I choose the row named "DatePicker"
  Then the highlighted row, heading and status name all read "DatePicker"
  And the sidebar search still contains "picker"
  And the body shows the DatePicker example
```

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/time/date_picker.rs`, `component/src/popover.rs`.

### Live Kit observation on Mac

The single date has a Clear action. The range ends four days after its start in this capture. Use the session date for relative examples.

### Symbols by state

The calendar uses [ChevronLeft](../../../design/kit-icons/chevron-left.svg) and [ChevronRight](../../../design/kit-icons/chevron-right.svg) for month navigation. Reverse the directions in right-to-left layouts.
The date picker trigger uses [Calendar](../../../design/kit-icons/calendar.svg).

Kit source under `crates/component/src` — `time/calendar.rs`, `time/date_picker.rs`.

### Resolve presets across month boundaries

Kit `date_picker_story.rs` uses the current local date. Both triggers are 280 pixels wide and support clearing.
The Default presets choose one day. Last Month subtracts 30 days, even when the preceding month has a different length.

```gherkin
Rule: Date presets fill one date or a range ending today
Scenario Outline: Choose a single date in March
  Given today is 15 March 2026 and Default is open
  When I choose <preset>
  Then Default selects <date>

  Examples:
    | preset     | date             |
    | Yesterday  | 14 March 2026    |
    | Last Week  | 8 March 2026     |
    | Last Month | 13 February 2026 |

Scenario Outline: Keep today as the second endpoint
  Given today is 15 March 2026 and Date range shows two months
  When I choose <preset>
  Then the first endpoint is <start>
  And the last endpoint is 15 March 2026

  Examples:
    | preset       | start            |
    | Last 7 Days  | 8 March 2026     |
    | Last 14 Days | 1 March 2026     |
    | Last 30 Days | 13 February 2026 |
    | Last 90 Days | 15 December 2025 |
```

<!-- kit-reference-end -->

## Context

The Kit registers [DatePickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L87) for DatePicker. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

The [Foundation application fixture](../checks/04-acceptance/confirmation.feature) has its own empty range and independent prefilled range.

```gherkin
Feature: DatePicker Foundation application fixture

  Rule: The user can confirm a corrected range

    Scenario: Confirm a corrected range
      Given the empty range draft runs from 29 February to 3 March 2028
      When I activate Confirm
      Then the picker closes and the field displays both dates
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Confirm a corrected range | The picker closes and the field displays both dates. |

## Scope

Own the example setup and observation needed to confirm a corrected range. The base and themed features own reusable behavior.

## Laws

L1. The field shows the accepted endpoints after confirmation.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Kit range selection

The Kit gallery accepts and displays the range when the user chooses the second valid date.
The first choice keeps the calendar open and the field shows its prompt.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Date fields | Small muted Calendar sits at the trailing edge until the clear control replaces it. Retain the icon on the appearance-free example. |
| Open picker | ChevronLeft and ChevronRight change months in the calendar. Mirror for right-to-left layout. |

### Light · Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading

[![Light · Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading](../../../design/explorer-review/reference/light/21-datepicker.jpg)](../../../design/explorer-review/reference/light/21-datepicker.jpg)

### Light · Default value tail, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style

[![Light · Default value tail, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the Kit cases in the preview and detail where available. Record each result for Local and signed Server modes.
Record the Foundation confirmation results separately. Runtime proof for the Foundation fixture is pending. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Set the desktop fixture to 8 March 2028 at 09:00. The gallery examples use separate December 2026 dates.

- **Default.** Open. Compare the initial date and clear control with the reference. [date_picker_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L197-L214)
  - [ ] Yesterday, Last Week and Last Month select 7 March, 1 March and 7 February 2028. Clear restores the prompt.
  - [ ] Saturday and Sunday reject focus and clicks. Friday accepts a click.
  - [ ] Check the initial Medium state and the 280-pixel width. [date_picker_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L204)
- **Date and time.** Open. Check the position and appearance of all three time fields. [date_picker_story.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L217-L248)
  - [ ] Advance one minute. The shared result includes seconds.
  - [ ] With seconds starts at nine in the morning after date selection. Advance one second and clear the field. [date_picker_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L233)
  - [ ] Advance the 12-hour clock through noon. Clear it without changing the minute example. [date_picker_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L240)
  - [ ] Compare all three fields at each toolbar setting. Check time input with the calendar open. [date_picker_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L226)
- **Disabled dates.** Open. Check the disabled state of blocked days inside each active control. [date_picker_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L251-L270) · [date_picker_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L258)
  - [ ] The interval rejects 7 and 14 March and accepts 13 March.
  - [ ] The excluded range rejects 8 and 15 March and accepts 16 March.
  - [ ] The custom rule rejects 1 and 5 March and accepts 6 March.
  - [ ] Each blocked day keeps its unselected state. The accepted change count stays unchanged.
  - [ ] Count dispatched actions for rejected input.
- **Date range.** Open. Compare the two visible months and the opener size. [date_picker_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L273-L283) · [date_picker_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L278) · [date_picker_story.rs:280](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L280)
  - [ ] The prefilled range stays at 8 through 12 March when the user edits the other range.
  - [ ] Check the 7, 14, 30 and 90 day presets. Clear the range and select 29 February through 8 March.
- **Empty range.** Open. Check the initial prompt, size and incomplete state with a screen reader. [date_picker_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L286-L296) · [date_picker_story.rs:291](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L291)
  - [ ] A click on 29 February selects only the first date. The field waits for the second date.
  - [ ] Select 3 March. The picker accepts both dates. Dismiss the next draft with Escape. Focus returns to the opener.
  - [ ] Apply each of the four presets and clear the range. The prompt reads “Range mode picker”. [date_picker_story.rs:293](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L293)
- **Year range.** Open. Compare the single month and check birthday selection with a pointer. [date_picker_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L299-L309) · [date_picker_story.rs:304](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L304) · [date_picker_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L306)
  - [ ] Select birthday accepts 1 January 1927 and 31 December 2028. [date_picker_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L308)
  - [ ] The year chooser excludes 1926 and 2029. Verify that 31 December 1926 and 1 January 2029 cannot receive focus.
  - [ ] Clear the birthday and verify the restored prompt.
- **Custom style.** Open. Compare the border, background, focus indicator and hit target. [date_picker_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L312-L323) · [date_picker_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L318)
  - [ ] Without appearance accepts 10 March by keyboard at both widths. [date_picker_story.rs:321](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L321)
- **Panel controls.** Open. Compare all eleven openers with the [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L614).
  - [ ] XSmall, Small, Medium and Large increase the measured default and plain opener heights together at both widths.
  - [ ] A range selected in the filtered preview remains in the detail in both modes.
  - [ ] Check Back, reset, retained scroll position and spoken announcements. Apply the [finish rule](../../../checks/explorer-coverage/README.md#finish-rule).

[Measured section layout and visual checks](../checks/04-acceptance/visuals.md)

## Foundation application confirmation checks

Run the [confirmation cases](../checks/04-acceptance/confirmation.feature) in the separate Foundation fixture.
Use 8 March 2028 at 09:00. Its independent prefilled range starts on 8 March and ends on 12 March.
Record the result in Local and signed Server. Runtime proof is pending.
