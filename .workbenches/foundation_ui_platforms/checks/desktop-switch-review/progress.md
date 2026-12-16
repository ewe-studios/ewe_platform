# Desktop Switch review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Switch checklist](../explorer-coverage/02-settings.md#switch).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) requires tests before implementation.
The shared macOS runner uses a simulated desktop.
The first check uses the working tree based on `b6f92fda5`.
The Switch files stay unchanged during the move from `16f189932` to `a543cfb5c`.
Local mode runs actions on the device. Signed Server mode sends actions with signed view state to the server.

## Results

The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The first run in `reference-followup-next-panels-baseline.log` records four failures.
Lines 370, 378, 384 and 390 show missing Security alerts, automatic downloads, reset and Medium controls.

The wider run in `reference-followup-next-panels-verification.log` stops before the desktop Switch checks.
Line 288 records one passing local [Switch integration check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/switch.rs#L8).
It sends the same value twice and observes one accepted change.

The [gallery check](https://github.com/ewe-studios/ewe_platform/blob/4ef63667b5c30af4f824c680ba8a367b299c05dc/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L213-L227) presses Space on Product updates in both modes.
The detail shows one accepted change. Back returns focus to Switch and keeps Product updates on.
Lines 95–98 of `reference-followup-fresh-switch.log` record the pass.

The shared runner uses `reference-followup-fresh-switch.log` for the following checks in both modes.
The binary fingerprint is `928f838f9c681ea2817eaca91f43d5212dd4928e45be995ade94028035c7fc76`.

| Log lines | Check | Observed result |
| --- | --- | --- |
| 3–18 | [Checkbox regression](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L228) | The disabled flag stays available for locked checkboxes. |
| 19–22 | [Story outcome](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L148) | Clicking Product updates and a locked switch gives one accepted change. |
| 23–66 | [Independent settings](https://github.com/ewe-studios/ewe_platform/blob/4ef63667b5c30af4f824c680ba8a367b299c05dc/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L75) | Each click changes one value. Space restores it and keeps focus and position. Five settings accept ten changes. |
| 67–94 | [Locked settings](https://github.com/ewe-studios/ewe_platform/blob/4ef63667b5c30af4f824c680ba8a367b299c05dc/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L118) | All six report disabled. Four stay on and two stay off. Click and Enter produce zero accepted changes. |
| 95–98 | [Preview and reset](https://github.com/ewe-studios/ewe_platform/blob/4ef63667b5c30af4f824c680ba8a367b299c05dc/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L208) | Preview and detail share one value. Back restores focus to Switch. Large persists. Reset restores Medium, zero changes and the initial values. |
| 99–102 | [Track size and color](https://github.com/ewe-studios/ewe_platform/blob/4ef63667b5c30af4f824c680ba8a367b299c05dc/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs#L164) | Both long tracks keep the expected dimensions. Active colors differ. Six measured rows fit at widths of 640 and 1320 pixels. |

Line 104 records five Switch passes and one Checkbox regression pass. No checks fail. The filter excludes 173 checks.
The [reference findings](learnings.md) identify the required values and track sizes.

## Current test locations

The [Switch migration record](../explorer-test-migration/switch.md) maps each historical check to the current acceptance and renderer tests.

## Remaining checks

- [ ] Compare wide and narrow captures in both themes with the [approved layout](../../design/explorer-review/README.md).
- [ ] Check the rounded groups, separators, long text, disabled appearance and colors.
- [ ] Verify a single spoken announcement and retained focus with a screen reader.
- [ ] Check other desktop hosts, web and mobile separately.
