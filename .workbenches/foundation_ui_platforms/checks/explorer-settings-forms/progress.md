# Explorer Settings and Forms verification

The initial Local and Server frame tests fail with six active cards.
The focused Local test opens all 29 Settings and Forms details and retains their filters.
The current Desktop frame checks see the exact set of 84 keys in both modes.
The Android capability test sees an interactive Menu and a Combobox update notice.

The macOS simulated desktop passes 30 tests with zero ignored.
Twenty-nine tests check one component panel each in Local and Server mode.
One test opens all six Settings and Forms case routes and checks their results in both modes.
A separate test checks Left and Right on the section selector. Enter changes the active section.
Another test opens Checkbox by pointer. It changes Product updates in the related case and returns.
The checkbox stays mixed. Back restores the original search and card focus.

| Group | Checked outcomes |
| --- | --- |
| Settings buttons and choices | Busy Button, mixed Checkbox, locked Switch and Radio, preference reset, slider, and Toggle groups. |
| Settings pickers and commands | Grouped Combobox, fixed Command height, split export, key hints, Menu, NativeMenu, Select, and Toolbar. |
| Form drafts and dates | Calendar, color preview and commit, date range, independent drafts, phone mask, and Select all. |
| Other Forms controls | Bounded number, code completion, questionnaire correction, rating, speech cancel, step orientation, multiline input, and time seconds. |
| Settings and Forms case routes | Three preference cases and three quantity cases with independent outcomes. |

See [the verification commands](check.md) the [older client issue](https://github.com/ewe-studios/ewe_platform/issues/2399), and the [section keyboard issue](https://github.com/ewe-studios/ewe_platform/issues/2406).

## Desktop presentation review

The initial macOS review shows narrow fields and a Calendar with four date buttons.
The focused test measures a Form email field at 192 pixels wide before the change.

The macOS simulated desktop passes 35 tests with zero ignored.
Both modes show full February and March grids, reach March from February with a key, and skip a disabled day.
DatePicker enables confirmation after both dates and accepts the cross-month range.
The Form email and quantity case fields meet the 280-pixel width and 44-pixel height targets.
The quantity case field stays inside the 390-pixel window.
Components and Stories retain independent category selections.

See [the Calendar issue](https://github.com/ewe-studios/ewe_platform/issues/2415).

The initial 1320-pixel capture shows a Form field with a 218-pixel interior.
The quantity case field interior spans 1156 pixels in that capture.
The corrected capture shows 396 pixels for the Form field and 398 pixels for the quantity case field.
The narrow capture shows one column for the gallery and the Calendar months.

The first detail scroll test leaves March 31 below the 640 by 760 pixel window after a wheel event.
The corrected test scrolls to March 31 and selects the date.
The next wheel event returns to Back. Back restores focus to the Calendar card.
Both simulated modes pass these checks.
The two collection viewport tests still pass with the new detail viewport.

The capture covers all 84 component details and 28 story details at each width.
Find it in the worktree at `artefacts/native-settings-forms-kiri/explorer-phase3-final-candidate`.
The 47 source hashes match before and after each capture.

See [the field width and viewport issue](https://github.com/ewe-studios/ewe_platform/issues/2417).
