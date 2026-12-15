# Calendar test migration

[Story 37](../../stories/37-calendar/STORY.md) covers selecting a calendar day.
[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the test migration.
The [shared specification][spec] puts each named action next to its expected result.
Each case opens a fresh gallery. It replays the preceding actions and checks before it runs the named action.
The [registration][registration] supplies 57 cases to each simulated desktop mode.
The five [renderer tests][renderer] each run in both modes.

Local mode runs application actions on the simulated desktop host.
In-process Server mode uses signed view state and a service within the test process.

| Original evidence | Shared behavior and expected observations | Renderer evidence |
| --- | --- | --- |
| [Panel outcome][outcome] | `TRAVEL_REJECTION` selects 1 March and clicks blocked 2 March. The selected marker stays on 1 March. | |
| [Travel preview][preview] | `TRAVEL_PREVIEW` selects 3 March in preview and opens detail with that date. Selecting 5 March keeps Single unselected. Back restores the Calendar focus, search text, and 5 March preview selection. | |
| [Month movement][month] | `MONTH_NAVIGATION` selects 29 February. Previous shows 31 January and hides 29 February. Next hides January, labels the view February, and restores the selected date. | |
| [Pickers][pickers] | `PICKERS` checks the first and last month choices, hidden dates, and disabled Next. It checks the January choice, month focus, year pages, year focus, February 2029 without leap day, and selection of leap day after returning to 2028. | |
| [Independent examples][independent] | `INDEPENDENT_EXAMPLES` shifts Multiple to March through May. Disabled moves to March, rejects focus on 1 March, and selects 2 March. Single and Travel keep their dates visible. Reset restores the Disabled February view while Multiple still shows May. | |
| [Four inline examples][inline] | Opening Calendar shows February in Single without the example chooser. | Both viewport sizes keep the four headings ordered. The renderer verifies month width, centering, day spacing, and the amount of April shown. |
| [Single month][single] | `SINGLE_MONTH` opens February without March. Right moves from 1 to 2 February. Enter selects 2 February and keeps focus. Pointer selects 3 February and clears 2 February. Reset clears 3 February. Back restores search and focus. | |
| [Horizontal scrolling][multiple] | `THREE_MONTHS` selects February separately in Single and Multiple. It scrolls and clicks 6 April. Only the Multiple selection changes. Reset clears April and preserves Single. | The months align horizontally. Vertical wheel input moves the page only. Horizontal wheel input preserves page position, exposes 6 April inside both viewports, and keeps it inside the window after selection. |
| [Recurring weekdays][disabled] | `RECURRING_WEEKDAYS` rejects focus and clicks on 2, 5, 6, 9, 12, and 13 February. Each click preserves 1 February. Right skips Wednesday, then both weekend days. Left returns from Monday to Friday. Enter updates selection after each skip. Reset clears Friday. | The accessible buttons expose the correct day labels and selected state for the available date and all six blocked dates. |
| [Last date][last] | `LAST_TRAVEL_DATE` scrolls a narrow view, selects 31 March, and clears it with Reset. It scrolls back to the top and clicks Back to restore Calendar focus. | The last date fits inside the vertical viewport and the page title keeps its position. |
| [Weekday alignment][alignment] | `TRAVEL_MONTH_BOUNDARY` focuses 29 February. Right moves focus to 1 March. Enter selects it and 2 March rejects focus. | Adjacent days share a row. The same weekday starts the same column in successive weeks. |

## Recurring weekday source link

[Issue 2535](https://github.com/ewe-studios/ewe_platform/issues/2535) tracks the stale recurring weekday link.
The story links to [the original recurring weekday test][historical-disabled] at its historical revision.
The [migration baseline][disabled] contains the expanded check.
The [shared recurring weekday cases][recurring] and [renderer accessibility check][accessible] supply the passing replacement evidence.

## Verification

The Mac ran the Component Explorer `desktop_headless` target with the `desktop-headless-acceptance` feature.
The clean baseline ran all eleven originals in 391 seconds. Each original covered both modes.
With the originals still registered, all 130 cases passed in 581 seconds.
This run includes 114 shared cases, five renderer tests and eleven originals.
Each renderer test covered both modes.

All 114 shared cases rejected a wrong observation after setup.
Separate faults in the year-page and Back checks produced 118 expected shared failures in total.
Each renderer test rejected its wrong observation in both modes.
The controlled run took 483 seconds.
The verification script restored the two temporarily changed source files byte for byte.

The final test discovery removed exactly the eleven original Calendar tests.
All 119 replacements passed in 461 seconds after retirement.
The scoped Rust formatting, documentation links and Calendar story coverage checks passed.

| Controlled observation | Expected failure |
| --- | --- |
| Report `Some(false)` for 1 March after the blocked travel click. | `clicking_the_blocked_travel_date_preserves_march_first` fails on the retained date. |
| Report that a blocked 5 February accepts focus. | `disabled_saturday_february_5_refuses_focus` fails on the input result. |
| Reverse the heading order. | `calendar_shows_four_ordered_examples_inline` fails on heading order. |
| Place the last travel date outside the viewport. | `calendar_vertical_scroll_reveals_the_last_date_and_keeps_title_fixed` fails on viewport containment. |
| Shift the weekday column. | `calendar_detail_aligns_weekday_columns_in_two_months` fails on column alignment. |
| Report that 2040 is absent on the next year page. | `next_year_page_replaces_2028_with_2040` fails on the visible year. |
| Report Friday focused after the arrow skips the weekend. | `right_skips_the_weekend_to_monday` fails on focus. |
| Report an empty search value when Back returns from Travel. | `back_restores_the_travel_preview_date_filter_and_focus` fails on retained search text. |
| Report an accessible toggle of `True` for 2 February. | `calendar_accessibility_toggles_only_the_selected_available_day` fails on the blocked date. |
| Set the measured April left coordinate after scrolling equal to its prior coordinate. | `calendar_wheel_axes_keep_april_inside_both_viewports` fails on horizontal movement. |

The replacement tests preserve the original selection and focus checks.
The rejected-date cases check retained selection. The emitted-effect count still needs a separate result.
The themed story uses 4 March. The migration keeps the dates from the original tests.
The 4 March example still needs a separate result.
Live signed Server, physical devices, browsers, Apple mobile, Android, and Kit visual checks require separate results.

[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/calendar/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/calendar/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/calendar_simulated_desktop.rs
[recurring]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/calendar/spec.rs#L167
[accessible]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/calendar_simulated_desktop.rs#L117
[outcome]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L316-L328
[preview]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L673-L708
[month]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L712-L732
[pickers]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L736-L787
[independent]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L791-L827
[inline]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L829-L874
[single]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L876-L907
[multiple]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L909-L988
[disabled]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L990-L1046
[last]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1048-L1084
[alignment]: https://github.com/ewe-studios/ewe_platform/blob/20b2450aa66a32596bc773ded7cbccae07d73c1b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L1086-L1112
[historical-disabled]: https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L831-L870
