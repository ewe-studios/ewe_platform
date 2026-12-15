# Desktop Dialog review

## 15 December 2026

[Story 07](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/STORY.md) and the [nine examples](../explorer-coverage/07-dialogs.md#dialog) define this check.
[Issue #2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks Explorer coverage.
[Issue #2466](https://github.com/ewe-studios/ewe_platform/issues/2466) tracks keyboard focus inside a dialog.

The shared macOS runner tests the working changes over `be398a401` without a visible window.
Local mode runs actions on the device. Signed Server mode verifies actions with the server.
The first five checks use both modes. The last check uses a local desktop fixture.

| [Test](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dialog_review.rs) | Observed result | Status |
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

Use this filter to repeat the six checks through the shared runner.

```sh
cargo test -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- dialog_review::
```

## Shared changes and remaining checks

- Register `mod dialog_review;` in `tests/desktop_headless/mod.rs`. Keep the other test registrations intact.
- Add only `explorer-dialog-compact` and `explorer-dialog-padded` after `explorer-share-modal` in `native-theme.json`.
- Pass the host focus lookup to the modal collector in `foundation_ui_native/src/desktop/host.rs`.
- Check the reviewed files on the remote branch before closing #2466.
- Linux and Windows results remain open. Visual comparison, screen reader output and captures remain open under the [approved plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md).
