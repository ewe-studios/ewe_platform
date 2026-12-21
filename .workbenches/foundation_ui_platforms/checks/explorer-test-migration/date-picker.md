# Date Picker test migration

[Story 38](../../stories/38-date-picker/STORY.md) covers drafting, correcting, and confirming a date range.
[Calendar](../../stories/37-calendar/STORY.md) covers allowed days.
[TimeField](../../stories/39-time-field/STORY.md) covers time segments.
[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.

The [shared specification][spec] names each checked action beside its expected result.
Each case opens a fresh panel. It replays the preceding actions and checks before it runs the named action.
The [registration][registration] supplies 62 cases to each simulated desktop mode.
Local mode runs application actions on the simulated desktop host.
In-process Server mode uses signed view state and a service within the test process.
The [renderer tests][renderer] run three tests on both modes.

| Original evidence | Action and expected result | Replacement |
| --- | --- | --- |
| [Partial range][partial] | Open the range. The opener reports expanded and Confirm rejects focus. Click 29 February to show the first endpoint. Confirm still rejects focus. | `PARTIAL_RANGE` checks opening and the first click. The renderer checks the selected February button. |
| [Partial range][partial] | The blocked 2 March rejects focus. Clicking it leaves Confirm unavailable and the change count at zero. Enter on 3 March shows both draft dates. | `blocked_range_endpoint_rejects_focus`, `blocked_range_endpoint_does_not_complete_the_range`, and `allowed_endpoint_completes_the_range_draft`. |
| [Partial range][partial] | Confirm returns focus to the collapsed opener and shows the range as the result. Reopen and select 1 March. Confirm rejects focus again. Escape returns focus and preserves the result, one change, and both neighboring values. | The last three cases in `PARTIAL_RANGE`. |
| [Presets][presets] | Select the 1, 7, and 30 day presets on the single picker. Check each date and the shared result. Clear restores its prompt. | The first four cases in `PRESETS`. |
| [Presets][presets] | For each range select 7, 14, 30, and 90 days. The start dates are 1 March, 23 February, 7 February, and 9 December 2027. The end stays 8 March 2028. Each selection updates the value and result. Clear each range. | Four preset cases and one clear case for each range in `PRESETS`. |
| [Presets][presets] | Reopen the cleared filled range. Select 29 February and 8 March. Confirm and read the new range. | `filled_range_can_confirm_new_dates_after_clear`. |
| [Disabled days][disabled] | Open the default, interval, excluded, and custom pickers in order. Try days 11/12, 7/14, 8/15, and 1/5. Each blocked day rejects focus. After each click, Confirm rejects focus and the accessible button reports the date and unselected state. | Sixteen focus and click cases in `DISABLED_DAYS`. The renderer verifies the accessibility tree for all eight days. |
| [Disabled days][disabled] | Check that the count still equals the number of earlier commits. Click and confirm permitted days 10, 13, 16, and 6. Check each picker value and the final count of four. | The second blocked click and permitted commit case for each picker in `DISABLED_DAYS`. |
| [Date and time][time] | Commit 9 March with minute, second, and twelve-hour precision. Focus the corresponding time segment before each Up key. Verify 09:01:00, 09:00:01, and noon after three hour steps. Verify the twelve-hour value shows PM. | `DATE_AND_TIME` checks the date commits and each of the five increments. |
| [Date and time][time] | Clear the seconds and twelve-hour pickers. Check both prompts and keep the minute value at 09:01 on 9 March. | The last two cases in `DATE_AND_TIME`. |
| [Birthday][birthday] | Start with the birthday prompt for each date. Type and submit one date. Confirm rejects focus on 31 December 1926 and 1 January 2029. Both limit dates enable Confirm and commit with Enter. | Six cases across `BIRTHDAY_BELOW`, `BIRTHDAY_MINIMUM`, `BIRTHDAY_MAXIMUM`, and `BIRTHDAY_ABOVE`. |
| [Sizes][sizes] | At 1320 × 1000 and 640 × 760 pixels, select four sizes in increasing order. Each plain opener height grows and equals the default opener height. Use Enter to confirm 10 March in the plain picker at each width. | `plain_picker_confirms_date_after_changing_sizes` checks the keyboard result. The renderer retains both viewports, the size comparisons, and the commit at each viewport. |
| [Preview][preview] | Search the gallery for DatePicker. Confirm the range from 29 February to 3 March. Check the preview result. Open detail and check the same result. | Two cases in `PREVIEW_RANGE`. |
| [Earlier range check][earlier] | Select 29 February with Enter. Confirm stays unavailable until 3 March completes the range. Read the committed result. | The separate settings forms check retains this case. |

## Verification

The Mac ran the Component Explorer `desktop_headless` target with the `desktop-headless-acceptance` feature.
The host used macOS 27.2.1 on arm64.
The clean baseline ran all seven originals in 129 seconds. Each original covered both modes.
With the originals in place, all 124 shared cases and all three renderer tests passed in a 427-second run.
Each renderer test covered both modes.

The controlled run changed the last captured observation in each named shared case after its setup and action.
It inverted Boolean results or replaced the captured text. All 124 cases failed at the controlled assertion.
The renderer run inverted the captured selected state or set the measured height to the previous height.
Each renderer test rejected its wrong result in Local mode and in-process Server mode.
The controlled run checked 130 failures in 329 seconds.
The fault script restored the three source files byte for byte.

The final discovery lists 1,333 tests and removes exactly the seven original Date Picker tests.
All 127 replacement tests passed after retirement in a 315-second run.
The separate settings and forms Date Picker check also passed.
Rust formatting, documentation links and story coverage checks passed.

Live signed Server, physical devices, browsers, Apple mobile, Android, and Kit visual checks require separate results.

[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/date_picker/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/date_picker/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/date_picker_simulated_desktop.rs
[partial]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L47-L95
[presets]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L97-L139
[disabled]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L141-L177
[time]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L179-L213
[birthday]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L215-L243
[sizes]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L245-L273
[preview]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datepicker_review.rs#L275-L299
[earlier]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L331
