# Desktop Dialog review

## 15 December 2026

[Story 07](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/STORY.md) and the [nine examples](../explorer-coverage/07-dialogs.md#dialog) define this check.
[Issue #2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks Explorer coverage.
[Issue #2466](https://github.com/ewe-studios/ewe_platform/issues/2466) tracks keyboard focus inside a dialog.

The shared macOS runner tests the working changes over `be398a401` without a visible window.
Local mode runs actions on the device. Signed Server mode verifies actions with the server.
The first five checks use both modes. The last check uses a local desktop fixture.

| [Test](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs) | Observed result | Status |
| --- | --- | --- |
| `cancel_restores_each_opener_and_keeps_the_unsent_draft` | Escape closes the inner dialog. Cancel restores the outer opener. The draft keeps the unsent edit. | Pass |
| `untitled_and_restart_dialogs_report_one_choice` | The untitled dialog has an accessible name. Restart requires an explicit choice. Reset clears the decision count. | Pass |
| `wheel_reaches_last_row_without_moving_footer_or_focus` | The wheel reaches row 14. Home and End move the list. Tab keeps its position. | Pass |
| `table_selection_and_selectable_text_stay_in_the_current_dialog` | The table selects one file. The clipboard contains the selected message. Dismissal restores focus. | Pass |
| `padded_rounded_and_compact_dialogs_keep_actions_in_reach` | The panel widths and content insets match. The footer controls remain reachable. | Pass |
| `modal_traversal_skips_hidden_and_disabled_messages` | Tab and Shift+Tab cycle between the two available messages. | Pass |

The geometry and scrolling checks use window widths of 640 and 1320 pixels.
The shared runner stores the following logs under `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-managed-combined.log` records five initial failures. Four openers and the accessible Date of Birth field are missing.
- `reference-followup-managed-verification.log` records four passes and one clipboard failure. Both Share checks and both Dialog integration checks pass.
- `reference-followup-managed-final.log` records 73 headless and six integration passes, with zero ignored.
  The results include all six Dialog checks, both Share checks and both Dialog integration checks after the [focus fix](learnings.md).

At the pinned revision, this filter repeats the six historical checks.

```sh
cargo test -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- dialog_review::
```

## Review handoff on 15 December 2026

- Register `mod dialog_review;` in `tests/desktop_headless/mod.rs`. Keep the other test registrations intact.
- Add only `explorer-dialog-compact` and `explorer-dialog-padded` after `explorer-share-modal` in `native-theme.json`.
- Pass the host focus lookup to the modal collector in `foundation_ui_native/src/desktop/host.rs`.
- Check the reviewed files on the remote branch before closing #2466.
- Linux and Windows results remain open. Visual comparison, screen reader output and captures remain open under the [approved plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md).

## 16 December 2026

[Issue #2510](https://github.com/ewe-studios/ewe_platform/issues/2510) migrates these tests.
The [assertion map](../explorer-test-migration/dialog.md) links the baseline and the new cases.
The shared Dialog examples register 47 cases per mode.
Four integration cases cover the host traversal fixture, accessibility labels, scroll bounds and styled surfaces.
Rust 2021 formatting passes. A standalone compile with a stub driver verifies the shared test registrations.
The macOS baseline passes all six originals.
The clean replacement run passes all 94 shared scenarios and four integration checks.
Controlled wrong observations fail at the intended assertions in all shared scenarios.
They also fail in both modes for each renderer check and once for the local host fixture.
The original module is retired. Discovery shows that only its six tests are removed.
Use this command to repeat the current Dialog checks.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- dialog:: dialog_integration::
```

Live signed Server, physical device input, browsers, Apple mobile, Android and visual evidence remain open.
