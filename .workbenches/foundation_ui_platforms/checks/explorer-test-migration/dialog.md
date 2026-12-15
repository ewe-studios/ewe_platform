# Dialog desktop test migration

[Issue #2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks this work.
[Story 79](../../stories/79-dialog/STORY.md) describes the Dialog outcomes.
The [original six tests](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs) supply the migration baseline.

The [shared examples](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/dialog/spec.rs) register 47 cases per delivery mode.
Each case starts a fresh simulated desktop and replays the preceding steps as Given.
The desktop registration runs the same scroll and style examples in the wide and narrow fixtures.
The [desktop driver](../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_dialog.rs) translates typed targets into desktop names.
The driver checks whether the current row and actions are in reach.
The [integration checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/dialog_simulated_desktop.rs) read the raw accessibility tree and exact geometry.
The two delivery modes are Local and in-process Server.

## Assertion map

| Original check | Migrated evidence |
| --- | --- |
| [Activation and click helpers](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L18-L33) | Activation must succeed. Pointer press and release use the measured target center. Both input paths redraw and check the surface error. |
| [Open and closed helpers](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L35-L47) | Shared cases check content bounds. Integration reads the expected labels. `Closed` redraws and checks absent content, opener focus and exact result. |
| [Default dialog](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L50-L89) | Type and submit `keep`, focus the draft, then press X. Check the captured draft contains X in lowercase. Click Open and check that the birth field appears. Integration reads Date of Birth. Type and submit `reply` and `20000101`. Activate Other Dialog. Integration reads its label. Escape returns focus to its opener and keeps both field values. Click Cancel and check the original opener, `Cancelled`, the exact captured draft and `Draft: keep`. Reopen through the keyboard. Integration reads Example dialog. Confirm through the keyboard and check the original opener and `Confirmed`. |
| [Untitled and restart](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L92-L123) | Open the untitled dialog through the keyboard. Check absent title bounds. Integration reads Dialog without Title. Escape returns to the untitled opener with `Cancelled`. Open through the keyboard and read Later. Integration reads Restart Now. Escape leaves the body visible at one decision. Click Later and check `Restart postponed` and opener focus. Reopen through the keyboard. Confirm through the keyboard and check `Restart requested`, opener focus and three decisions. Activate Reset and check zero decisions. |
| [Scrollable](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L126-L165) | Shared cases check that row 1 is visible and the rows have focus. The wheel reaches row 14 and keeps focus and both actions in reach. Home shows row 1. End shows row 14. Tab focuses Cancel and keeps row 14 visible. A click on Confirm checks `Confirmed` and opener focus. Integration reads Dialog with scrollbar. At each width, it checks that row 14 starts absent or below the viewport. The shared wheel driver sends a pointer event at the viewport center with a vertical delta of minus 480 pixels. Integration compares row 14 against the original viewport and checks unchanged Confirm bounds. It compares exact row bounds after Home, End and Tab. |
| [Data table and selectable text](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L168-L206) | Open through the keyboard. Integration reads Dialog with Table. Notes starts clear. A click selects Notes. Keyboard activation selects Brief and clears Notes. Escape returns to the table opener with `Cancelled`. Open the message through the keyboard and check focus on it. Integration reads the message label. Tab focuses Cancel. Shift+Tab returns to the message. A click keeps focus on the message. Use the platform shortcuts for Select All and Copy. The clipboard equals `Select this message.`. Confirm through the keyboard and check `Confirmed` and opener focus. |
| [Padding, style and compact](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L209-L263) | At each width, the shared cases open through the keyboard and check that Cancel starts and ends within the expected limits. Integration reads Custom Dialog Title or Done. It checks a centered painted surface at the expected scaled width and left edge. It checks body insets of 40, 24 and 16 pixels within one pixel. Keyboard Cancel closes the two wider panels with `Cancelled`. Pointer Done closes the compact panel with `Done`. Each action restores the corresponding opener. |
| [Modal traversal fixture](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs#L265-L299) | The [integration case](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/dialog_simulated_desktop.rs) keeps the original host action and fixture. Focus starts on the first available message. Shift+Tab and two Tabs visit the last, first and last messages. |

The integration suite has four tests. The three Explorer integration tests use both delivery modes.
The scroll and panel tests cover 1320 × 720 and 640 × 720 pixel windows.
The padding and custom style surfaces are 480 pixels wide. The compact surface is 400 pixels wide.

## Controlled faults for the shared run

| Change the observation | Expected failing example |
| --- | --- |
| Report that Other Dialog's opener lacks focus after Escape. | `escape_restores_inner_opener_and_preserves_form_fields` |
| Report that the captured unsent draft changed. | `pointer_cancel_restores_opener_and_keeps_unsent_draft` |
| Report an incorrect decision count after the blocked Escape. | `escape_keeps_restart_open_and_decisions_unchanged` |
| Report that the final row is outside the original viewport. | `wide::wheel_shows_final_row_and_keeps_actions_reachable` |
| Add Cancel to the copied message. | `copy_reads_only_the_selected_message` |
| Report a compact inset that is two pixels too large. | `styled_dialogs_paint_centered_surfaces_and_expected_insets` |

## Verification on macOS

Rust 2021 formatting passes on the edited Rust files.
A standalone compile with a stub driver lists 47 tests per delivery mode.
The host fixture matches the baseline. The local paths and pinned baseline resolve.

All six originals pass from the clean baseline executable in 56.92 seconds.
The 104-case run with the originals takes 118.48 seconds.
All 47 Local and 47 in-process Server scenarios pass.
Three renderer cases pass in both modes. The host traversal fixture also passes.
A wrong observation after the checked input makes each of the 94 shared cases fail at the intended assertion.
A separate run makes each renderer check fail in each mode. The host fixture detects a wrong focus result after Shift+Tab.
The runner checks the controlled assertion message for each failure in 112.52 seconds.
The three changed files return to their clean bytes before the final build.
All 98 replacements pass after retirement in 111.40 seconds.
Discovery removes exactly the six originals. The target discovers 1,951 tests.
The Cargo test target uses the `desktop-headless-acceptance` feature.

## Open evidence

- The copy case covers keyboard selection. Touch selection and copying two words remain open.
- Live signed Server, live devices, browser, Apple mobile and Android results remain open.
- The original test checks theme geometry. Kit visual comparison, screen reader output and captures remain open.
