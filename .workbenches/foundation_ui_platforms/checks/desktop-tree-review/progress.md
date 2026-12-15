# Desktop Tree review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) covers this [Tree example](../explorer-coverage/05-collections.md#tree).
The initial shared run uses macOS and the working changes on `be398a401`.
A headless check runs the desktop application without a visible window.
Local mode runs commands on the device. Signed Server mode sends commands to the host with signed state.

The first three [tests](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs) fail before the change.
The selected path, preview Actions button and folder menu are missing.
The fourth test uses the shared secondary click support after it becomes available.
All four tests pass in both modes in the shared verification run.

| Check | Observed result |
| --- | --- |
| [File commands](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L29) | Pointer input expands Documents and selects Project brief.pdf. Shift-F10 opens its menu. Open, Rename and Delete show the file name. Copy offers Name and Path. Each choice closes the menu. Reset clears the result. |
| [Preview](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L91) | Arrow keys move focus. Enter selects the file. Closing Copy and its parent records no command. Collapse removes the file from the visible and accessible rows. Reopening the folder in detail restores selection. |
| [Folder focus](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L134) | Shift-F10 targets the focused folder while the file has selection. Escape restores folder focus. Rename identifies Documents. |
| [Secondary click](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L162) | The first version selects the invoked row on right-click. Copy Path shows `Documents/Project brief.pdf` for the file and `Documents` for the folder. |

The sample shows command choices. It does not open, rename or delete real files or change the clipboard.
The checks inspect the accessible tree item and menu item roles and names.

The shared logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-managed-combined.log` records the three initial failures.
- `reference-followup-managed-verification.log` records four passes. Other panels have failures.
- `reference-followup-managed-final.log` records 73 desktop passes and six integration passes before the extended checks.

## Extended checks

The [pinned source audit](learnings.md#pinned-reference-audit) adds four checks and strengthens the right-click check.
In `reference-followup-tree-input-expanded-baseline.log`, three Tree checks and the existing collection context check pass.
Five Tree checks fail before the next change.

| Check | First failure |
| --- | --- |
| [Separate context target](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L162) | Right-click replaces the original selection. |
| [Folder menu](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L211) | Open appears on a folder. |
| [Row input](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L236) | A click on the folder label does not expand the folder. |
| [Appearance](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L284) | Keyboard and pointer instructions are missing. |
| [Root selection](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L320) | The toolbar lacks Select Item. |

The public Tree now offers optional file rows with icons. It reports the selected index in visible order.
The desktop host separates Space selection from Enter on a selected entry.
The panel stores the context target separately.

### Verification

The macOS run uses the working changes on `7f7aaefba`.
In `reference-followup-tree-expanded-verification.log`, all eight Tree tests and the [original collection regression](https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L103) pass.
The [collection migration](../explorer-test-migration/collection-viewports.md) maps the file actions to the current checks.
Three unrelated Input tests fail in this run. Both delivery modes pass the Tree checks.

- Right-click highlights the target without changing selection. Copy Path uses that target. The highlight clears and focus returns.
- The folder menu excludes Open. A divider separates Copy and Delete. Delete reports the folder and leaves selection empty.
- Dragging away cancels a click. A full click selects and toggles the folder. Space selects the file.
- Enter requests Rename on the selected file or folder. The first two visible positions report indices 0 and 1.
- The frame border changes color with focus. Folder icons change on expansion. The child icon starts 16 pixels farther in.
- The path follows the index below the rows. The instructions describe keyboard and pointer input.
- Select Item chooses both roots across eight choices. The same seed repeats the sequence after a filter removes all roots.
- With no roots, Select Item leaves the selection and result empty. Reset clears the filter.

The next combined run, `reference-followup-tabs-tree-input-final.log`, passes all 35 desktop checks, including these eight Tree checks.

## Keyboard navigation, command counts and Back

The next baseline, `reference-followup-tree-input-second-baseline.log`, shows three failures in the original Local flow.
These checks also run in signed Server mode after the Local checks pass.

- [Keyboard navigation](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L369) leaves focus on the file when the menu opens.
- [Command count](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L415) cannot find an initial count.
- [Back](https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L453) carries the open menu into the gallery.

### Final shared verification

The shared macOS runner records the working changes in `reference-followup-tree-input-second-verification.log`.
The checkout reaches `3e33a22b6` during this verification cycle.
All 27 desktop checks pass. The three separate Input integration checks also pass.
The desktop run includes all 11 `tree_review::` tests and the existing collection context regression.
Each Tree test runs in Local and signed Server modes.

- Shift-F10 focuses Open. Down moves through Rename to Copy. Right opens Copy and focuses Name. Down moves to Path.
- Escape returns to Copy. A second Escape restores file focus without a command. Enter on Path reports the file path and restores focus.
- Each of the five menu commands increases the accepted count by one. Enter on the selected file adds one Rename.
- Dismissal and submenu navigation leave the count unchanged. Reset returns the count to zero.
- Back retains the filter, gallery focus and file selection. The preview and reopened detail both hide the menu.

## Remaining work

Compare wide and narrow captures in light and dark modes. No Tree capture accompanies this run.
Verify screen reader announcements before closing the coverage rows.
The local fixture does not reproduce recursive directory loading or ignored files.
No live file operation or clipboard change occurs.

## Shared File tree scenarios

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) moves the historical observations into
[shared File tree scenarios and desktop integration checks](../explorer-test-migration/tree.md).
The migration record maps the eleven historical checks and gives the controlled wrong observations.
The macOS Cargo run and controlled wrong observations remain pending here.
