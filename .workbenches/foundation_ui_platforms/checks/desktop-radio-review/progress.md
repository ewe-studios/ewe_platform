# Desktop Radio review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Radio examples](../explorer-coverage/02-settings.md#radio).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) requires Express to stay selected after a pickup attempt.
The shared macOS runner uses a simulated desktop and the working tree based on `1431a9807`.
Local mode runs actions on the device. Signed Server mode sends signed view state to an in-process service.

## Results

The shared runner stores logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The file `reference-followup-radio-binding-green.log` records six passes and no failures at line 115.
The frame check tests the desktop decoder directly. The other five checks run in both modes.

| Log lines | Public check | Result |
| --- | --- | --- |
| 17 | [Description rules](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L235) | The desktop accepts zero or one text description. It rejects a second description and a nested button. |
| 18–49 | [Pointer and accessibility](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L62) | Pickup stays disabled and Express stays checked. Monthly, Lifetime and Yearly each work. Standard works again. |
| 50–65 | [Preview and Back](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L176) | Express carries into detail. Back focuses Radio. Reopening keeps Monthly. Reset restores Standard and Yearly. |
| 66–101 | [Sizes and layout](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L117) | All six indicators measure 12, 14, 16 and 18 pixels at 640 × 760 and 1320 × 1000. Both selections stay unchanged. |
| 102–109 | [Keyboard](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L96) | Tab reaches Yearly. Right selects Lifetime. Shift-Tab returns to Express. Up and Down skip Pickup. |
| 110–113 | [Existing delivery check](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L162) | Enter selects Express. A click on Pickup keeps Express selected. |

The [accessibility check](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L27) verifies one radio button per label, its checked state and the disabled flag.
The pointer check verifies each description and its rendered dimensions.
See [failure evidence and fixes](learnings.md).

## Open checks

The compact preview shows Delivery without descriptions. Detail shows both groups and four size buttons.
The reference uses a size menu. The checks cover the size choices and leave menu interaction open.
Check event counts, assistive activation and spoken feedback.
Capture light and dark themes at both widths. Compare spacing and the reference group width of 320 pixels.
This run does not cover a live network or other hosts.
