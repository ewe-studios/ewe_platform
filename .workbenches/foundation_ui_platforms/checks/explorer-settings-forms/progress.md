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
