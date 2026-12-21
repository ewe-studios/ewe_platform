# Desktop Badge review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) covers the [Badge examples](../explorer-coverage/06-visuals.md#badge).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires acceptance tests before implementation.
The shared macOS runner uses a simulated desktop on branch `feature/ui-coverage-controls`.
Local mode runs actions on the device. Signed Server mode sends signed view state to the server.

## Results

The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
The baseline uses binary fingerprint `9a011aee8a55f7bc69e72a133103913715f46ff23bc250c6ae94aa26ee4e01bf`.
In `reference-followup-radio-badge-datatable-priority.log`, line 330 confirms that Inbox and the dot already work.
Lines 85, 159, 400 and 475 show four failures.
The panel lacks Clear, the bell count, the Medium size control and the blue count.

The shared runner uses binary fingerprint `7a0064a9e9d706e134210df35fbc8b95ba9f297b825173ced68eb8cbb6eb1a96` for the final checks.
Run these filters on the linked desktop test executable from the worktree.

```sh
target/uat/build/component_explorer/5075f0e4ae1ced1c/out/desktop_headless-5075f0e4ae1ced1c badge_review:: desktop_review_layout::desktop_review_badge_pin sample_routes::assigned_visual_sample_outcomes --test-threads=1
```

Lines 3 to 11 of `reference-followup-badge-green-linked.log` show seven passes and no failures.
Each test runs in both modes.

| Line | Test | Result |
| --- | --- | --- |
| 3 | [Clear](https://github.com/ewe-studios/ewe_platform/blob/8f8ea964d91e3e3d8826f1717e125a86fdec236b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L207) | Zero hides the count. Inbox, the dot and pin remain available. Inbox restores 3. |
| 4 | [Icon and Count](https://github.com/ewe-studios/ewe_platform/blob/8f8ea964d91e3e3d8826f1717e125a86fdec236b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L59) | Each pair shows 3 before 99+. The accessible labels keep 103. |
| 5 | [Inbox and Dot](https://github.com/ewe-studios/ewe_platform/blob/8f8ea964d91e3e3d8826f1717e125a86fdec236b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L37) | Enter retains focus. A pointer click restores 3. Reset restores 3. The dot has no number. |
| 6 | [Size and Color](https://github.com/ewe-studios/ewe_platform/blob/8f8ea964d91e3e3d8826f1717e125a86fdec236b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L128) | Four sizes change the geometry. The painted colors match. Nested indicators stay apart. |
| 7 | [Badge icon and Nested](https://github.com/ewe-studios/ewe_platform/blob/8f8ea964d91e3e3d8826f1717e125a86fdec236b/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/badge_review.rs#L86) | The status labels remain distinct. The count 212 shows 99+. |
| 8 | [Document pin geometry](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/badge_simulated_desktop.rs#L186) | The historical geometry check moved to the renderer test. It passes in Local and Server modes, at both widths and in both reading directions. |
| 9 | [Gallery](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L59) | Reset restores 3. Back returns focus to Badge. |

The [Badge assertion map](../explorer-test-migration/badge.md) links each current test observation to its assertion.
The separate `document_keeps_its_text_and_pin_status` case reads Document and Pinned. It remains separate from story outcomes B1–B5.
The shared driver cannot prove that the accessible name belongs to the pin. [Issue 2523](https://github.com/ewe-studios/ewe_platform/issues/2523) tracks this limit.

## 16 December 2026

After the legacy Badge pin layout case retires, the Badge filter passes 41 tests.
This includes 18 Local cases, 18 in-process Server cases and five renderer integration cases.
The filtered run reports 959 filtered cases. The final `-- --list` output shows 1,000 tests and zero benchmarks.
It lists 41 Badge entries, both new pin registrations, and no retired layout case.
The renderer pin check passes at both widths, in both reading directions and delivery modes.
Altered Document text and Pinned-to-Unpinned labels fail both new registrations at the expected assertions.
The two registrations pass after exact restoration. The source matches the clean original.

## Remaining checks

- [ ] Compare the preview and detail at both widths in light and dark themes.
- [ ] Review the [reference differences](learnings.md) and check announcements with a screen reader.
- [ ] Verify Linux and Windows separately. Web and mobile results remain open.
