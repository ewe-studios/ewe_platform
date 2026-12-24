# Calendar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/11-calendar.jpg)

[Dark appearance · 11-calendar](../../../../design/explorer-review/reference/dark/11-calendar.jpg)

## Verification

Use the [measured section checks](visuals.md). Run all 39 cases in Local and signed in-process Server modes.
Each case starts with a fresh gallery. Only `page_description` compares the page description text.
The order check measures its lower edge. Grid measurements and icon checks run separately.
Read the [executable cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/calendar/spec.rs).
The desktop and signed session fixtures supply 16 December 2026 as the host date before opening the gallery.
Each named case starts at 1320 × 1000. The horizontal scroll case switches to 640 × 760.

Run these checks from the repository root.

```sh
cargo test -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- calendar::desktop:: calendar_integration::
cargo test -p component_explorer --features desktop-headless-acceptance --test integration -- server_sessions::calendar::
```

The desktop integration tests compare all three frame positions and sizes at 1141 × 1399 in both themes.
They check accessible day states, horizontal and vertical scrolling, and the separate travel preview.
In the narrow view, scroll to February and select 6 February.
The selected day must stay visible. Single month must keep its original selection.
The accessibility test reads all 31 December dates and checks the unavailable weekdays on the rendered buttons.
The travel preview starts on 1 March 2028. It rejects 2 March and accepts 3 March.
The three additional keyboard cases run in both delivery modes for [issue 2783](https://github.com/ewe-studios/ewe_platform/issues/2783).
The week case moves left, uses Home and End, then selects Saturday with Enter.
The month and year cases check Page Up and Page Down with and without Shift.
Focus moves independently. The previous selection stays until Enter selects the focused day.

The signed session chooses dates in separate examples and selects 29 February 2028 in Single month.
It checks that the other two selections stay unchanged and that Wednesday has no action.
A separate signed test sets the clock to local noon on 16 December 2026.
It checks the opening month and the current day without a date override.

Record failures separately for each mode.

| Gallery example | Executable case in each mode |
| --- | --- |
| Open Calendar | `open_calendar` |
| Select December 15 in Single month | `select_december_fifteen` |
| Choose next month | `next_crosses_year` |
| Choose previous month | `previous_restores_december` |
| Select Tuesday December 15 | `select_available_tuesday` |
| Choose Wednesday December 16 | `reject_wednesday` |
| Choose Saturday December 19 | `reject_saturday` |
| Choose Sunday December 20 | `reject_sunday` |
| Select February 29 | `select_leap_day` |
| Inspect the first week in Single month | `november_precedes_december` |
| Compare the adjacent days | `compare_adjacent_days` |
| Advance the three-month view | `advance_three_months_by_one` |
| Scroll the three-month example horizontally | `scroll_to_february` |
| Open the month heading | `show_twelve_months` |
| Choose February | `choose_february` |
| Open the year heading | `show_twenty_years` |
| Choose 2028 | `choose_year_2028` |
| Inspect the final week | `inspect_final_week` |
| Read the Calendar page description | `page_description` |
| Compare section order and alignment | `section_order_and_alignment` |
| Measure Single month | `single_month_geometry` |
| Measure Multiple months | `multiple_months_geometry` |
| Measure Disabled dates | `disabled_dates_geometry` |
| Compare navigation icons | `navigation_icons_and_placement` |
| Exclude extra Calendar controls | `exclude_extra_controls` |
| Compare the visible headings and descriptions | `headings_and_descriptions` |
| Check all three initial grids | `today_without_selection` |
| Move right one day | `right_moves_without_selection` |
| Move down one week | `down_moves_one_week` |
| Move up one week | `up_returns_one_week` |
| Press Space on December 15 | `space_selects_only_single` |
| Check unselected today in light mode | `unselected_today_in_light` |
| Select today in light mode | `selected_today_in_light` |
| Select yesterday in light mode | `adjacent_selection_in_light` |
| Check disabled today in light mode | `disabled_today_in_light` |
| Check unselected today in dark mode | `unselected_today_in_dark` |
| Select today in dark mode | `selected_today_in_dark` |
| Select yesterday in dark mode | `adjacent_selection_in_dark` |
| Check disabled today in dark mode | `disabled_today_in_dark` |
