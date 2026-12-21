# Desktop Checkbox review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Checkbox checklist](../explorer-coverage/02-settings.md#checkbox).
The [plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#extend-desktop-coverage-in-parallel) requires tests before implementation.

The shared macOS runner uses a simulated desktop window on the working tree based on `be398a401`.
Local mode runs application actions on the device. Signed Server mode sends actions with signed view state to the server.
A mixed checkbox means that the user selects some files in a group.

## Results

All nine Checkbox checks pass. Seven run in both modes. The negative link fixture and the integration check run locally.
The fixture supplies test links and a controlled application response.

The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-managed-combined.log` lines 112, 349, 822 and 940 record four missing controls before implementation.
- `reference-followup-managed-verification.log` lines 50 and 65 show missing disabled data in the diagnostic output and zero matching links.
- `reference-followup-managed-final.log` records 73 passing desktop checks and six passing integration checks. The filters exclude 46 and 40 checks respectively.

The table gives the final log line for each passing Checkbox check.

| Line | Check | Observed result |
| --- | --- | --- |
| 41 | [Disabled choices](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L228) | Checked, Unchecked and Locked file retain their values. Pointer input changes nothing. Enter cannot focus them. Each reports disabled and zero accepted changes. |
| 141 | [Independent choices](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L96) | A click and Space each change only the target once. Six choices return to their initial values after 12 changes. |
| 147 | [Link restrictions](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L350) | An unknown key, an unregistered name, a disabled link and a rejected action each produce zero requests. Only the rejection reports an application error. |
| 179 | [Mixed groups](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L169) | Selecting Notes in the preview leaves Photos clear. The project group selects all, clears all and accepts three individual changes. Back preserves the workflow. Reset restores both groups. |
| 184 | [Size controls](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L254) | XSmall, Small, Medium and Large change both measured dimensions by −8, −4, 0 and +4 pixels relative to Medium. The count stays at one. Reset restores Medium. |
| 192 | [Terms link](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L287) | One link has the name “terms of service”. A click and Enter each request `https://github.com` once. The checkbox stays clear on the first request and selected on the second. |
| 511 | [Related story](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L568) | The Settings visit preserves mixed selection. Back restores the search and focus on Checkbox. |
| 525 | [All files](https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L135) | Notes selects one file. All files selects two. Reset clears both. |
| 673 | [Local integration](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/catalog.rs#L44) | Repeated requests for the same value keep the control identity and count. Reset clears the count. |

## Remaining checks

- [ ] Compare wide and narrow captures in light and dark themes with the [approved layout](../../design/explorer-review/README.md).
- [ ] Check wrapping, disabled appearance, size presentation and the inline terms link.
- [ ] Verify spoken output and real desktop browser handoff. See the [inspection limits](learnings.md).
- [ ] Verify other desktop hosts, web and mobile separately.

The six independent controls fit horizontally at 640 by 760 and 1320 by 1000 pixels.
These measurements do not establish visual parity.
