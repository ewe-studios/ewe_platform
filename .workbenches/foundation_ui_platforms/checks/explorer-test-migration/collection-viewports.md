# Collection Viewports check migration

[Issue 2510][issue] tracks the migration of two [desktop checks][original].
The [shared scenarios][spec] use named user actions and a fresh fixture for each test.
The [desktop registration][registration] runs all 12 scenarios in Local mode and in-process Server mode.
The [desktop driver][driver] reads the rendered visibility of named rows.
The [renderer test][renderer] measures the Scrollbar row in both modes.

## Original assertions

The table records all 19 assertions in the two original test bodies.
The fixture preserves each input and each transition between examples in their original order.
Each scenario puts earlier actions in Given and the action under test in When.

| Story and feature | Original assertions | Replacement |
| --- | --- | --- |
| [DataTable][datatable-story] · [Gallery][datatable-feature] | [46–50][old-sort]. Sort by title. Notes stays selected and the report reads “One batch loaded”. | [Sort titles][sort] checks the selection flag and the exact batch report. |
| [DataTable][datatable-story] · [Gallery][datatable-feature] | [51–57][old-load]. Send four vertical pointer wheel increments of −160 pixels. The report reads “Two batches loaded”. | [Load the second batch][load] sets up the first three increments. The fourth is the trigger. |
| [DataTable][datatable-story] · [Gallery][datatable-feature] | [58–62][old-cap]. A further vertical wheel increment of −240 pixels leaves the report at “Two batches loaded”. | [Scroll past the loaded batch][cap] checks the exact report after the extra increment. |
| [VirtualList][virtual-story] · [Base][virtual-base] | [63–70][old-reveal]. Return from DataTable to the catalog. Open VirtualList and return to Row 50. The whole row is within the viewport vertically. | [First return to Row 50][reveal] checks full vertical visibility through the driver. |
| [VirtualList][virtual-story] · [Gallery][virtual-feature] | [71–80][old-top]. Top shows all of Row 1 vertically and the report still reads “Selected: Row 50”. | [Top after the first return][top] checks both results. |
| [VirtualList][virtual-story] · [Base][virtual-base] | [81–86][old-return]. Return to Row 50 again. The whole row is within the viewport vertically. | [Return after Top][return] checks full vertical visibility again. |
| [Scrollbar][scrollbar-story] · [Gallery][scrollbar-feature] | [87–96][old-scrollbar]. Return from VirtualList to the catalog. Open Scrollbar and enable Wide rows. Wheel horizontally by −180 pixels. The first row moves left and keeps its top position. Move scrollbars. The full row bounds stay the same. | [Horizontal wheel and track placement][renderer] checks both axes and full bounds. |
| [Empty][empty-story] · [Gallery][empty-feature] | [105–111][old-empty]. Submit “missing”. The project report reads “No projects found”. | [Submit an unmatched project query][empty] checks the exact report. |
| [Empty][empty-story] · [Gallery][empty-feature] | [112–113][old-clear]. Clear search leaves the project query empty. | [Clear the project query][clear] checks the empty value. |
| [List][list-story] · [Gallery][list-feature] | [114–117][old-go]. Return from Empty to the catalog. Open List and choose Go To. Item 50 has named bounds. | [Go to Item 50][go] reads the presence of the row from the host. |
| [List][list-story] · [Gallery][list-feature] | [118–123][old-filter]. Submit “missing”. The report reads “No selected row” and Item 50 has no named bounds. | [Submit an unmatched list query][filter] checks the report and the absence of the row. |
| [Tree][tree-story] · [Gallery][tree-feature] | [124–133][old-menu]. Return from List to the catalog. Open Tree and expand Documents. Select and focus the file. Shift-F10 opens “Actions for Project brief.pdf”. | [Open the selected file menu][menu] checks that focus succeeds in Given and reads the exact title after the shortcut. |
| [Tree][tree-story] · [Base][tree-base] | [134–136][old-collapse]. Close the file menu and collapse Documents. The file has no named bounds. | [Collapse after closing the file menu][collapse] checks the absence of the file. |

Named activation still uses Enter. Search still focuses its input, types the query and submits it with Enter.
Both vertical and horizontal wheel input go to the center of the same named viewports as before.
The [DataTable wheel helper][wheel] sends the original vertical pointer event.
The original visibility predicate checks the whole virtual row against the vertical limits of its viewport.
List and Tree still use named row presence for the old bounds assertions.

## Controlled wrong observations

Change the captured value after the action. Repeat each fault separately in both delivery modes.

| Replacement | Temporary change to the captured value |
| --- | --- |
| [Sort titles][sort] | Report Notes as unselected. In a separate run, report “Two batches loaded”. |
| [Load the second batch][load] | Report “One batch loaded”. |
| [Scroll past the loaded batch][cap] | Report “Three batches loaded”. |
| [First return to Row 50][reveal] | Report Row 50 as hidden. |
| [Top after the first return][top] | Report Row 1 as hidden. In a separate run, report “No selected row”. |
| [Return after Top][return] | Report Row 50 as hidden. |
| [Horizontal wheel and track placement][renderer] | Replace the moved left edge with its start value. Change the captured top edge and final bounds in separate runs. |
| [Submit an unmatched project query][empty] | Report an empty project message. |
| [Clear the project query][clear] | Report “missing” as the query value. |
| [Go to Item 50][go] | Report Item 50 as absent. |
| [Submit an unmatched list query][filter] | Report “Selected: Item 50”. In a separate run, report Item 50 as present. |
| [Open the selected file menu][menu] | Report “Actions for Documents”. In a separate run, report that focus failed in Given. |
| [Collapse after closing the file menu][collapse] | Report Project brief.pdf as present. |

## Verification and limits

Rust formatting and desktop metadata compilation passed on the Mac.
The source audit matched all 19 original assertions and resolved 14 historical links and 31 local links.
The written coverage check passed for all six story records.
The Cargo test build uses the default profile and the assigned Mac Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

The combined run checks both migrations. The table shows elapsed test time in seconds, without build time.

| Run | Result | Seconds |
| --- | --- | --- |
| Before retirement | All six originals, 94 replacements and 34 existing Button Save tests pass. Discovery lists 2,721 tests. | 922.49 |
| Controlled changes | All 200 runs fail at the expected assertion. | 306.95 |
| After retirement | All 94 replacements and 34 existing Button Save tests pass. Discovery removes exactly six originals and lists 2,715 tests. | 761.99 |

Each temporary edit changes a captured observation after a real simulated desktop input or view read.
The runner restores the edited files byte for byte before retirement and the final build.
Scoped Rust formatting and Git whitespace checks pass. The coverage check passes for all 118 workbench stories.

All 24 acceptance registrations and the renderer pass on the Mac.
The 32 shared probes change returned state or the captured file focus result.
The renderer detects three changed measurements separately in each mode.

Live signed Server, physical input, browser, Apple mobile, Android, screen reader and Kit visual checks remain open.
The Scrollbar proof measures the content offset. Track positions need separate evidence.
The VirtualList proof uses the Explorer return command. The Kit alignment examples need separate evidence.
The Empty proof reads the query value after clearing it. The rest of the reset state needs separate evidence.

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[original]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs
[datatable-story]: ../../stories/68-data-table/STORY.md
[datatable-feature]: ../../stories/68-data-table/features/03-story.md
[virtual-story]: ../../stories/60-virtual-list/STORY.md
[virtual-base]: ../../stories/60-virtual-list/features/01-base.md
[virtual-feature]: ../../stories/60-virtual-list/features/03-story.md
[scrollbar-story]: ../../stories/63-scrollbar/STORY.md
[scrollbar-feature]: ../../stories/63-scrollbar/features/03-story.md
[empty-story]: ../../stories/92-empty/STORY.md
[empty-feature]: ../../stories/92-empty/features/03-story.md
[list-story]: ../../stories/59-list/STORY.md
[list-feature]: ../../stories/59-list/features/03-story.md
[tree-story]: ../../stories/70-tree/STORY.md
[tree-base]: ../../stories/70-tree/features/01-base.md
[tree-feature]: ../../stories/70-tree/features/03-story.md
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_collection_viewports.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/collection_viewports_simulated_desktop.rs#L12
[wheel]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_datatable.rs#L99
[sort]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L34
[load]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L42
[cap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L51
[reveal]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L61
[top]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L71
[return]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L85
[empty]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L95
[clear]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L105
[go]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L111
[filter]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L117
[menu]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L131
[collapse]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L139
[old-sort]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L43-L50
[old-load]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L51-L57
[old-cap]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L58-L62
[old-reveal]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L63-L70
[old-top]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L71-L80
[old-return]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L81-L86
[old-scrollbar]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L87-L96
[old-empty]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L105-L111
[old-clear]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L112-L113
[old-go]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L114-L117
[old-filter]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L118-L123
[old-menu]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L124-L133
[old-collapse]: https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs#L134-L136
