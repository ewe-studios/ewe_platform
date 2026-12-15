# Desktop Progress review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Progress checklist](../explorer-coverage/07-dialogs.md#progress).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires matching values and cancellation.

The shared macOS runner uses the working tree on `feature/ui-coverage-controls` from `e32935962`.
Local mode runs actions on the device. Signed Server mode sends signed view state to the host.
The [original desktop tests](https://github.com/ewe-studios/ewe_platform/blob/1e5b638e28f3a483fc86c47cdeb6b46f57d29670/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs) request both modes without a window.
See the [migration record](../explorer-test-migration/progress-control.md) for the current tests.
The runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

## Results

The first run uses `reference-followup-toggle-stepper-avatar-progress-baseline.log`.
All four Progress tests failed in Local mode before they reached Server mode.
The preview shows Sample upload. The panel lacks Play, Loading and the selected Medium control.

The new build succeeds in `reference-followup-final-controls-green-compile.log`.
The executable fingerprint is `3072ba8907a032d4e305c757bb4d5109f81071efde056b1661d2320ffd82c9c9`.
The first retry stops during the cancellation test.
The log `reference-followup-progress-overlap-interrupted.log` contains no completed result.

| Test | Checks after the source audit | Result |
| --- | --- | --- |
| [Presets](https://github.com/ewe-studios/ewe_platform/blob/1e5b638e28f3a483fc86c47cdeb6b46f57d29670/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L28) | Change the preview, open the detail, check four values and return. | Failed at the selected Button assertion on line 42. |
| [Loading](https://github.com/ewe-studios/ewe_platform/blob/1e5b638e28f3a483fc86c47cdeb6b46f57d29670/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L55) | Click Loading. Change the value. Restore both percentages with Enter. | Failed at the selected Loading Button assertion on line 63. |
| [Circular sizes](https://github.com/ewe-studios/ewe_platform/blob/1e5b638e28f3a483fc86c47cdeb6b46f57d29670/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L83) | Press Enter on each size and check the selected state and final width. | Failed at the initial Medium Button assertion on line 87. |
| [Cancellation](https://github.com/ewe-studios/ewe_platform/blob/1e5b638e28f3a483fc86c47cdeb6b46f57d29670/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/progress_review.rs#L104) | Compare Start, Cancel, Play, the first step, completion and Reset. | Passed in both modes. |

The [source audit](learnings.md) explains the fixed width and playback steps.
Visual review remains open for both widths and both themes. No new captures belong to this check.

Before the assertion correction, the macOS runner recorded one pass and three failures in `reference-followup-progress-green.log`.
The corrected tests use `selected_flag` in five Button assertions.

## Corrected verification

The test reads the selected Button state. All four Progress tests and the prior panel outcomes test pass in both modes.
See `reference-followup-progress-selected-green.log`. The runner reports five passes, zero failures and zero ignored tests.
