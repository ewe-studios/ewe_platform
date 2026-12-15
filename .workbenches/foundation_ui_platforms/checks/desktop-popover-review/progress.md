# Desktop Popover review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Popover checklist](../explorer-coverage/07-dialogs.md#popover).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires boundary placement and focus after dismissal.

The shared macOS runner tests the desktop without opening a window.
Local mode runs actions on the device. Signed Server mode sends actions with signed view state to the server.
The runner builds the working tree on `feature/ui-coverage-controls`. The review base is `4ef63667b`.
The tested binary has fingerprint `9a011aee8a55f7bc69e72a133103913715f46ff23bc250c6ae94aa26ee4e01bf`.

## Results

The runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The following counts cover only the eight Popover tests.

| Log | Passed | Failed | Finding |
| --- | --- | --- | --- |
| `reference-followup-next-panels-baseline.log` | 0 | 8 | The original panel only offers format options. |
| `reference-followup-sidebar-popover-focused.log` | 5 | 3 | Two tests find an open popup. One measures the flat interior. |
| `reference-followup-fresh-popover.log` | 6 | 2 | Both greetings lose a space after the comma. |
| `reference-followup-priority-popover-linked.log` | 8 | 0 | All eight tests pass in both modes. |

Line 12 of the final log records 100.41 seconds, zero ignored tests and 181 excluded tests.
The [findings](learnings.md) explain the corrections and [issue 2477](https://github.com/ewe-studios/ewe_platform/issues/2477).

| Final log line | Desktop test | Observed result in both modes |
| --- | --- | --- |
| 3 | [Anchor](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L259) | All eight edges align within one pixel. The arrow center lies within three pixels of the selected edge. |
| 4 | [Async submenu](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L185) | Copy and each loaded item report their own result. An earlier request cannot replace the new loading message. |
| 5 | [Boundary](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L225) | At 1320 × 1000 and 640 × 760 pixels, only the bounded popup stays inside its pane. Both stay inside the window. |
| 6 | [Custom style](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L165) | The background changes. The painted corner radius decreases. |
| 7 | [Default](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L53) | Close gets initial focus. Escape and a pointer click return focus to the respective triggers. |
| 8 | [Form](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L73) | The field gets focus. Reopening after Escape shows `keep`. Submit returns focus to Popup Form. |
| 9 | [Right click](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L126) | A primary click leaves the popup closed. Secondary click and Shift+F10 open it. Dismiss reports the result. |
| 10 | [List](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/popover_review.rs#L92) | Search gets focus. Scrolling reveals Item 9. Searching for 7 removes Item 6. Selection, Enter and Escape restore focus. |

## Existing panel regression

The [28-panel test](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509-L519) passes in both modes.
Lines 3–5 of `reference-followup-popover-legacy-linked.log` record one pass, zero failures, zero ignored tests and 189 excluded tests in 4.07 seconds.
The [Popover steps](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L277-L286) activate `popover-open` and find `popover-form`.
They activate `popover-close` and verify that the form disappears.
The [test driver](https://github.com/ewe-studios/ewe_platform/blob/e4b4e86e7d0012a82a48ef58376cb303d48f592e/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L61-L74) then applies the replies to `popover-reset` and `panel-back`.
It does not inspect the resulting values, focus or scroll position.

## Remaining checks

- [ ] Compare new wide and narrow captures in both themes with the [approved layout](../../design/explorer-review/README.md).
- [ ] Check the preview and values after Reset. Verify focus and scroll position after Back.
- [ ] Verify reading order, roles and one spoken dismissal with a screen reader. The tests read accessible text.
- [ ] Verify other desktop hosts, web and mobile separately.

## 16 December 2026

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) moves the eight checks into shared Popover scenarios and desktop integration tests.
The [migration record](../explorer-test-migration/popover.md) maps the earlier assertions to the new cases.
The migration registers 76 scenarios in each mode and five integration cases that run both modes.
The macOS static check verifies Rust formatting, types, evidence links and scenario registrations.
The shared Cargo run and controlled wrong observations remain pending.
