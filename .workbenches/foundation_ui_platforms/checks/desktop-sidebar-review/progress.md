# Desktop Sidebar review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Sidebar checklist](../explorer-coverage/04-navigation.md#sidebar).
The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-desktop-checklist) requires tests before implementation.
The shared macOS runner tests a simulated desktop. Local mode runs actions on the device.
Signed Server mode sends actions with signed view state to the server.

## Results

All eight Sidebar tests pass together after the project button fix. Each test runs in both delivery modes.
The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
Lines 341 to 391 of `reference-followup-next-panels-checkpoint.log` show all eight failures before implementation.

The first run uses `reference-followup-sidebar-popover-focused.log`.
It records seven Sidebar passes, one Sidebar failure and three Popover failures.

| Line | Test | Result |
| --- | --- | --- |
| 10 | [Disclosure](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L295) | The disclosure control opens children independently. Click to open also opens them on parent selection. Compact mode hides the switch and disclosure. |
| 70 | [Context](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L321) | Shift and F10 show the parent or child context label. Dismiss keeps Home selected. |
| 257 | [Dynamic children](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L220) | Child A and Child B update the path. The switch keeps the selection. Removing the children selects Design Engineering. |
| 285 | [Return](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L82) | Research notes survives focus changes, both collapse modes, Back and return. The parent and Home links update the path. |
| 331 | [Placement](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L114) | Both sides preserve selection at 1320 × 1000 and 640 × 760 pixels. Fixed mode removes the toggle. Reset restores Home. |
| 415 | [Routes](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L155) | Four platform groups expose their children. Quantum and Travel reject pointer activation, focus and direct invocation. |
| 421 | [Project](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L247) | Create fails after the user types a name. The second run checks the fix. |
| 425 | [Workspace](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L268) | Three cards and three activities show their values. The company menu offers three choices. Selecting Meta Platforms updates the header. |

The second run uses local changes on `a543cfb5c`.
Lines 35 to 46 of `reference-followup-datatable-expanded-verification.log` show the project test passing after the [button fix](learnings.md).
The prompt rejects empty input. Cancel closes it. Create adds one atlas route. The user can return to atlas. Reset removes it.
The two DataTable tests in that run fail separately.

## Focused repeat

[Commit 106346ccc](https://github.com/ewe-studios/ewe_platform/commit/106346ccc) contains the tested Sidebar changes.
The shared macOS runner repeats all eight tests with the same executable as the second run.
Lines 3 to 222 of `reference-followup-fresh-sidebar.log` show eight passes, zero failures and zero ignored tests in 108.11 seconds.
The filter excludes 171 other tests.

## Test migration

The [migration record](../explorer-test-migration/sidebar.md) maps all eight historical tests to shared examples and desktop integration.
On macOS, all eight historical tests and all 156 replacements pass before retirement.
Controlled wrong observations trigger the intended assertions in both delivery modes.
After retirement, all 156 replacements pass again. Discovery removes exactly the eight historical tests.

## Remaining checks

Compare the light and dark captures at both widths.
Check the reference decorations and the About link before closing the visual review.
