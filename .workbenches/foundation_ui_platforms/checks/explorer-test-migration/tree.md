# Tree example check migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.
The [Tree story](../../stories/70-tree/STORY.md) defines the selection result.
The [gallery feature](../../stories/70-tree/features/03-story.md) describes the File tree checks.

Each [shared scenario][spec] starts with a fresh desktop fixture and applies one trigger.
Earlier inputs prepare that trigger in their original order.
The [desktop registration][registration] runs each scenario once in Local mode and once through an in-process Server.
The [renderer checks][integration] read the accessibility tree, compare paint and geometry, and replay the seeded root choices.
The desktop driver translates the user inputs and observations to the named host controls.

| Original test and assertion range | Shared scenarios and observations | Desktop integration |
| --- | --- | --- |
| [File commands][old-file] | [Pointer selection through Reset][file]. The closed folder hides the file. Disclosure reveals the file. A pointer click selects it and displays its path. Each Shift-F10 opens Actions for the file with Copy closed. Opening Copy shows both choices. Pointer Open and keyboard Rename, Copy Name, Copy Path and Delete report their exact results. Each command closes the menu and submenu. Reset removes the path and result and reports no selected file. | Check the file TreeItem. Check Open at each reopen and both Copy items before each Copy command. |
| [Preview][old-preview] | [Preview keyboard input through detail Rename][preview]. Right expands the folder. Down moves focus to the file. Enter selects it. Close discards Copy and leaves no result. The first Left focuses the parent. The second Left collapses it and removes the visible file and Actions control. Reopening Documents in detail restores selection. Actions starts with Copy closed. Rename reports the retained file. | Collapse removes the file from the preview accessibility tree. |
| [Folder context][old-folder-context] | [Focus, Escape and Rename][folder-context]. Focus on Documents keeps file selection. Shift-F10 names Documents. Escape from Rename closes the menu, restores folder focus and leaves the result empty. Reopening the menu and choosing Rename reports Documents. | |
| [Secondary click][old-secondary] | [Both secondary click targets][secondary]. Space selects the other row before a secondary click. The invoked row gains the context menu without taking selection. Only the file menu offers Open. Pointer Copy then pointer Path reports the invoked row's path. The menu closes and focus returns to the invoked row. Selection stays on the other row. The second case follows the first command. | Both invoked rows change background while the menu is open. Both return to their original background after Copy Path. |
| [Folder menu][old-folder-menu] | [Folder menu and Delete][folder-menu]. Rename appears and Open stays hidden. Keyboard Delete reports Documents and leaves the folder unselected. | Open has no accessible menu item. The visible divider has positive height and sits between Copy and Delete. |
| [Folder row inputs][old-row] | [Canceled drag through folder Rename][row]. Drag away leaves the folder collapsed and unselected. A full click expands and selects index 0. Space selects index 1 without a command. Enter reports file Rename. A second folder click hides the child and selects the Documents path. Enter renames the folder and keeps it collapsed. | |
| [Appearance][old-appearance] | [Instructions and detail path][appearance]. Instructions name Enter and right-click. After keyboard expansion and named Enter on the file, the path names that file. | Closed and open folder icons, child icon, 16-pixel indentation, focus border, and index and path placement. |
| [Seeded root selection][old-root] | [Filter and Select Item][roots]. A missing match hides Documents. Select Item leaves index and result hidden and reports no selected file. When roots are present, the path agrees with the selected root. | Eight choices contain each root and use only root paths. The seed repeats all eight after an empty attempt and Reset. |
| [Copy arrows][old-arrows] | [Menu focus, cancel and accept][arrows]. Shift-F10 focuses Open. Down moves to Rename and Copy. Right focuses Name. Down focuses Path. Escape closes Copy, focuses Copy and keeps Rename visible. A second Escape closes the parent, returns file focus and leaves no result. Reopen and repeat the arrow inputs. Enter reports the path, closes the menu and restores file focus. | |
| [Command count][old-count] | [Initial, canceled, accepted and reset counts][count]. The initial and canceled counts are zero. The count before each menu command equals the previous total. The count increases once after each alternating pointer or keyboard activation. Each command closes the menu. File Enter raises the count to six. Reset returns it to zero. | |
| [Back][old-back] | [Back and return to detail][back]. Path is visible in Copy before Back. Back retains the filter, focus and file selection in the preview. Both menus close. Returning to detail retains selection and keeps the menu and result absent. | |

## Controlled wrong observations

The fault run changes captured values after the setup and input.
It uses the last observation in most cases. It also changes selection, a command result, a command count, and the retained filter.
The Back case rejects both an empty filter and a visible Copy Path in separate runs.

The renderer run changes one captured value per case and mode.

| Renderer check | Temporary change |
| --- | --- |
| Accessible roles | Report the file TreeItem as missing. |
| Collapsed preview | Report the hidden file TreeItem as present. |
| Secondary click highlight | Use the previous background while the menu is open. |
| Folder menu divider | Use a height of zero pixels. |
| Icon indentation | Use a gap of 15 pixels. |
| Seeded root selection | Swap two different roots in the repeated sequence. |

## Verification

The Mac ran the Component Explorer `desktop_headless` target with the `desktop-headless-acceptance` feature.
The clean baseline ran all eleven originals. Each original covered both modes.
With the originals still registered, all 126 shared cases and all six renderer tests passed.
Each renderer test covered both modes.

All 126 shared cases rejected a wrong observation.
The separate Back faults produced 128 expected shared failures in total.
Each renderer test rejected its wrong observation in Local mode and in-process Server mode.
The script restored both source files byte for byte.

The final test discovery removed exactly the eleven original Tree tests.
All 132 replacement tests passed after retirement.
The retained Collection Viewports context test passed in both modes.
Rust formatting, documentation links and story coverage checks passed.
Four test processes ran each phase. The baseline took 106 seconds and the combined run took 214 seconds.
The fault run took 203 seconds. The final run took 194 seconds.

Live signed Server, physical device input, browser, Apple mobile, Android, screen reader use and Kit visual comparisons remain open.
The fixture has two fixed roots and one child. The Kit loader and its exclusions have separate coverage needs.

[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/desktop.rs
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs
[integration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tree_simulated_desktop.rs
[file]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L90
[preview]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L224
[folder-context]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L312
[secondary]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L350
[folder-menu]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L451
[row]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L469
[appearance]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L560
[roots]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L578
[arrows]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L603
[count]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L709
[back]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs#L778
[old-file]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L29-L88
[old-preview]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L91-L131
[old-folder-context]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L134-L159
[old-secondary]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L162-L197
[old-folder-menu]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L211-L233
[old-row]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L236-L281
[old-appearance]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L284-L318
[old-root]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L320-L362
[old-arrows]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L369-L405
[old-count]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L415-L450
[old-back]: https://github.com/ewe-studios/ewe_platform/blob/72c215aca682ed14db2645a424099b1dba9db5f0/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs#L453-L475
