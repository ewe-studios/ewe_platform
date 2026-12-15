# Desktop review corrections

Updated 15 December 2026.

## Baseline

At a 640-point width, the detail sample ends at 620 points.
The last Rating option ends at 759, Pagination Next at 694, and the GridLayout occupied control at 739.
The Badge pin overlays 32 points of its label on the wide viewport.
The detail color for Finish is lost after the save action. EditorDiff has no Original heading.
The quantity range is absent from the card, and the French return label names Components.
The nine-case run records these eight failures and passes the Calendar weekend navigation test.

## Final verification

On macOS the exact product test binary passes 75 headless tests.
The integration binary passes 44 tests after the fixture recognizes the French Updated list case.
Neither suite skips tests.
The desktop checks exercise Local and signed Server actions, including right-to-left Badge layout through the Arabic language route.

The [correction captures](../../design/explorer-review/corrections-2026-12-15/README.md) cover 1320 by 1000 and 640 by 760 points in light and dark.
The 60 original images include enabled and disabled Button states, EditorDiff with and without line numbers, and both Badge reading directions.
The window list reports zero visible windows during capture.
The temporary diagnostic overlay is removed after the capture. Product source hashes match the pre-capture files.
The images use Local delivery. The automated tests also verify signed Server delivery.

| Issue | Result |
| --- | --- |
| [2444](https://github.com/ewe-studios/ewe_platform/issues/2444) | The compact signed revision keeps Calendar wheel axes independent. |
| [2449](https://github.com/ewe-studios/ewe_platform/issues/2449) | The compact signed revision reveals the active rail row. |
| [2445](https://github.com/ewe-studios/ewe_platform/issues/2445) | Rating, Pagination and GridLayout wrap their named controls inside the narrow panel. |
| [2446](https://github.com/ewe-studios/ewe_platform/issues/2446) | EditorDiff labels both columns and scrolls paired rows together. |
| [2447](https://github.com/ewe-studios/ewe_platform/issues/2447) | The quantity card and detail use the same 1–2000 range. |
| [2450](https://github.com/ewe-studios/ewe_platform/issues/2450) | Button paint follows availability before and during a save. |
| [2451](https://github.com/ewe-studios/ewe_platform/issues/2451) | All 28 workflows use a translated return label for Stories. |
| [2452](https://github.com/ewe-studios/ewe_platform/issues/2452) | The Badge pin has its own space at the logical end and visible contrast. |

Calendar month and year navigation and gallery-to-detail parity remain open in the [reference audit](../explorer-coverage/03-forms.md#calendar).
