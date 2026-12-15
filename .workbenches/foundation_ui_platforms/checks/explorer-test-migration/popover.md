# Popover test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.
The [Popover story](../../stories/85-popover/STORY.md) defines the temporary form outcome.
Each [shared scenario][spec] starts with a fresh fixture. Earlier inputs prepare its one trigger.
The [registration][registration] runs the same scenarios in Local mode and with an in-process Server.
The [desktop driver][driver] reads visible results. The [integration tests][renderer] measure the rendered surface.

| Original check | Shared scenarios and observations | Desktop integration |
| --- | --- | --- |
| [Default][old-default] | `DEFAULT`. Open the panel and read the default message. Close has focus. Escape closes the popup and restores Default focus. Pointer Open shows the greeting. Pointer Close restores Open focus. Reopen Default and dismiss it with Escape. | The greeting divider has positive width. |
| [Form][old-form] | `FORM`. Open Popup Form. The field takes focus and the hint names Submit. Type `keep` before Escape. Escape closes the form and restores its trigger. Reopen with the pointer and read `keep`. Submit closes the form and restores its trigger. | |
| [List][old-list] | `LIST`. Open the list and find focus on Search and text for Item 0 through Item 9. Scroll before selecting Item 9 by pointer. Selection closes the list and restores its trigger. Reopen and type 7. Item 6 disappears and Item 7 is available. Search keeps focus. Enter closes the list and restores its trigger. Reopen and repeat the close and focus checks with Escape. | Item 9 starts outside the viewport or has no bounds. Its full bounds lie inside the original viewport after scrolling. |
| [Context][old-context] | `CONTEXT`. Close the default popup by pointer and restore Default focus. Primary click leaves the context popup closed. Secondary click shows the bottom-right greeting. Dismiss closes the popup, restores the context trigger and reports the exact dismissal message. Shift+F10 exposes Dismiss. Escape closes the popup and restores the trigger. | |
| [Style][old-style] | `STYLE`. Open the greeting and close it with Escape. Open the styled popup and read its description. Escape closes it and restores its trigger. | Compare opaque rounded paint at the content bounds. The background differs and the top-left corner radius decreases. |
| [Submenu][old-submenu] | `ASYNC_MENU`. Copy reports its exact result, closes the popup and restores the trigger. Start loading, wait half the delay and cancel with Escape. For each of three attempts, reopen and show Loading. Attempt to activate Loading. The input fails and the first loaded item is absent. At half the delay Loading still appears. At full delay Loading disappears and all three choices appear. Choose the next item and verify its number, closure and focus. Each fresh case replays the earlier inputs, including the canceled request. | |
| [Boundary][old-boundary] | Two viewport fixtures share one sequence. Open each pane and dismiss with Escape. The popup closes and focus returns to its trigger at both sizes. | At 1320 × 1000 and 640 × 760 pixels both popups stay inside the window. The bounded popup stays inside its pane. The free popup extends left of its pane. |
| [Anchors][old-anchors] | `ANCHORS`. Arrow starts off. For all eight positions read the popup text after opening. Escape closes the popup and restores that trigger. Click Arrow, check it turns on, and repeat for all eight positions. | Each popup is on the correct trigger side and aligns within one pixel. Measure tip presence in both states. When on, the tip center is within three pixels of the selected edge. |

The desktop helper checks surface errors after draws that follow activation, pointer input or dismissal.
The driver reads accessible text from the desktop tree. The shared examples use text, visibility, focus and values as observations.

## Controlled wrong observations

Apply one temporary change at a time. Run the named check, then restore the captured observation.

| Observation | Temporary change | Check that must fail |
| --- | --- | --- |
| Focus | Report that the form input lacks focus. | `opening_popup_form_focuses_its_input` |
| Draft | Report incorrect draft text after reopening. | `reopening_popup_form_reads_the_unsaved_draft` |
| Filter | Report Item 6 as visible after typing 7. | `typing_seven_filters_the_list_and_keeps_search_focus` |
| Dismissal | Report an open popup after primary click. | `primary_click_leaves_the_context_popup_closed` |
| Rejected activation | Treat the Loading control as accepting Enter. | `loading_one_rejects_activation` |
| Result | Report incorrect result text after choosing item 2. | `loaded_item_two_reports_its_result_and_restores_focus` |
| Paint | Compare the original background with itself. | `popover_style_changes_the_painted_background_and_radius` |
| Geometry | Report the last row bottom one pixel beyond the viewport. | `popover_scroll_reveals_the_last_row_within_the_viewport` |
| Placement | Report the bounded popup bottom one pixel beyond its pane. | `popover_boundary_clamps_only_the_bounded_pane_at_both_widths` |
| Divider | Report a zero-width divider after opening the greeting. | `popover_greeting_paints_a_divider_with_positive_width` |
| Tip | Invert the captured tip presence when Arrow is on. | `popover_arrow_and_eight_anchors_follow_the_trigger_edges` |

## Verification

The migration registers 76 scenarios per simulated mode and five integration cases that each run both modes.
The macOS check verifies Rust formatting, types, 40 original assertion sites, scenario registrations and 28 evidence links.
On macOS, all eight originals pass from the clean baseline executable.
With the originals still registered, 76 Local and 76 in-process Server scenarios pass.
All five desktop renderer cases pass. Each renderer case runs in both modes.
A wrong observation after the checked input makes each of the 152 shared cases fail at its assertion.
One wrong measurement makes each of the five renderer cases fail in each mode.
The test runner checks the expected assertion message for each failure.
Both changed sources return to their original bytes before the clean build.
The boundary fixtures share the updated sequence. All eight affected registrations pass and detect wrong focus.
All 157 replacements pass after retirement. Discovery removes exactly the eight originals.
The Cargo test target uses the `desktop-headless-acceptance` feature and the default test profile.
The original run takes 106.10 seconds. The comparison run takes 281.81 seconds.
The controlled run takes 264.78 seconds. The final run takes 259.38 seconds.
Discovery reports 1,719 tests before retirement and 1,711 after retirement.
The form check verifies the visible draft and focus. The original checks have no submission counter or outside-focus example.
The Copy check reads its result message. It has no clipboard observation.
Live signed Server, physical device input, browser, Apple mobile, Android, screen reader speech and Kit image comparisons remain open.

[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/popover/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/popover/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/popover/infra/drivers/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/popover_simulated_desktop.rs
[old-default]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L53-L70
[old-form]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L73-L89
[old-list]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L92-L123
[old-context]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L126-L149
[old-style]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L151-L182
[old-submenu]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L185-L222
[old-boundary]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L225-L256
[old-anchors]: https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L259-L320
