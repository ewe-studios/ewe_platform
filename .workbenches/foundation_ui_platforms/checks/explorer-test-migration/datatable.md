# DataTable example check migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.
The [DataTable story](../../stories/68-data-table/STORY.md) defines the record identity and navigation goals.
The [gallery feature](../../stories/68-data-table/features/03-story.md) lists the table controls and export example.

Each [shared scenario][spec] starts with a fresh fixture and applies one trigger.
Earlier inputs prepare the trigger in their original order.
The [desktop registration][registration] runs each scenario once in Local mode and once through an in-process Server.
The [driver][driver] sends inputs to the controls and reads the visible results.
The [renderer checks][integration] measure the layout and inspect accessible rows.
They send wheel events at both edges of the viewport, the visible part of the table.
The export cases read comma-separated values (CSV) from a memory destination.

## Assertion map

The two original assertions in [the Enter helper][old-enter] still require successful focus and the exact focused control before Enter.
The original [selected row helper][old-selected] checks the selection mark, one accessible Row with the exact label, and the selection summary.
The shared cases check the mark and summary. The renderer checks inspect the accessible Row at the corresponding steps.

| Original observation | Shared examples and expected observations | Desktop renderer evidence |
| --- | --- | --- |
| [File and stock layout, initial order, title sort][old-file-sort] | [File sort and wheel][file-sort]. Opening detail shows rows 0 through 3 and columns 1 through 4. Project brief starts before Notes. The pointer selects Notes. Enter on Sort by title places Notes before the brief. The selection summary is `Selected: Notes`. Notes has a selection mark and the brief has none. One batch is loaded. | [Viewport bounds][viewports] place the file list inside the detail page and above stocks. The stock viewport has the height of four rows. [Accessible Notes][notes] finds one selected Row after the sort. |
| [File wheel, return and reset][old-file-wheel] | [File sort and wheel][file-sort]. Five downward inputs report two batches. After five upward inputs, Notes stays selected with the same summary. Guide precedes Notes. Load More rejects focus. Reset reports `No selected row` and Load More accepts focus. | [Accessible Notes][notes] checks the optional wheel transfer to the detail page. The displaced file list is above its old position. Its center is outside the detail viewport. Correcting the page scroll restores the exact bounds. Returning to the start exposes one selected Notes Row. |
| [Generated file in preview and detail][old-preview] | [Narrow preview][preview]. Enter on Task file 3 selects its key in preview. Opening detail retains the key and `Selected: Task file 3` summary. Back retains the preview selection. | [Generated file accessibility][preview-a11y] finds one selected Row named `Task file 3` after the narrow preview opens detail. |
| [Four toolbar changes][old-toolbar] | [Stock settings][settings]. Size 48 and header 40 each report 5,000 rows and 45 columns. Row count 100 reports 100 rows and 45 columns. Four extra columns report 100 rows and 49 columns. Record 1 stays selected after each change. | |
| [Go To targets and looping][old-navigation] | [Stock navigation][navigation]. Cell 5:3 shows and selects record 6, column 3. Cell 10:7 shows and selects record 11, column 7. Bottom shows record 5,000 and Top shows record 1. Up keeps record 1 without Loop. With Loop, record 1 accepts focus and Up selects record 5,000. Clear removes that row's mark. | |
| [Six toggled controls][old-options-focus] | [Stock options][options]. Resize, Move, Sort, Select Column, record 1 and its first cell each accept focus when enabled and reject it when disabled. Select Column marks its control. Enter on the cell marks record 1, column 1. | |
| [Column geometry, headers, refresh and loading][old-options-render] | [Stock options][options]. Disabling groups hides group headers. Enabling row headers shows index 1. With Fixed off, Next hides record 1, column 44. The value at record 1, column 7 exists before refresh and changes after refresh. Loading hides record 1 and blocks Export focus. Ending loading shows record 1. | [Stock geometry and stripe][options-render] checks that widening increases the cell width. Moving increases its left coordinate. Stripes draws the second record's stripe. |
| [Pointer and keyboard stock context][old-context] | [Stock context and lazy load][context]. The secondary click opens the size choice for record 1. After the size choice, record 1 accepts focus. Shift-F10 and Enter on the detail choice select record 1. | [Context menu height][context-render] shows that the secondary click and size 48 increase that row's height. |
| [Stock lazy load][old-lazy] | [Stock context and lazy load][context]. The six Bottom requests report 5,200, 5,400, 5,600, 5,800, 6,000 and 6,000 rows. Each reports 45 columns. The last request reports completion. | |
| [Missing detail destination][old-export-missing] | [Missing detail destination][export-missing]. Export reports a missing export directory. | |
| [Detail export and overwrite][old-export] | [Detail export][export]. Loading blocks Export focus and leaves zero bytes. After loading, export writes one header and 100 records. It starts with ID, Name, Market and Symbol. It ends the header with four extra columns and Price. Record 100 is first, and record 1 is last with the quoted name `"Oak, Inc."`. The second export reports an existing export. The destination bytes stay the same. | |
| [Scroll and sort with record 50][old-fifty] | [Record 50][fifty]. Top hides record 50. Direct scrolling restores it with selection. Record 50 accepts focus and Down selects record 51. Reverse sort retains record 51 and it accepts focus. Down in reverse order selects record 50. | |
| [Size, header and capacity choices][old-capacity] | [Size and capacity][capacity]. Five row sizes retain record 1. Each row count from 100 through 1,000,000 reports the expected row total and 45 columns. Record 1 stays selected and record 20 stays outside the rendered range. At 1,000,000 rows, the extra-column choices report 49, 53, 61, 77 and 45 columns. Record 1 remains selected. | [Size geometry][size-render] measures row heights of 24, 28, 34, 40 and 48 pixels. It measures header heights of 40, 48 and 48 pixels. |
| [Scroll two viewports][old-independent] | [Independent viewports][independent]. Direct stock scroll reveals record 11. Direct file scroll loads batch two and keeps record 11 visible. Returning to the first files keeps Notes selected and displays `Selected: Notes`. | [Independent layout][independent-render] compares both unchanged row positions and checks the one accessible selected Notes Row after the return. |
| [Wheel axes and both edges][old-wheel-edges] | | [Wheel routing][wheel-render] preserves both positions after horizontal motion. A 56-pixel wheel input moves the inner list. The opposite input returns it while the page stays still. The first file passes upward when the page is inset. Two large downward events load batch two and show Task file 20 while the page stays still. Two large upward events restore the first file and pass upward to restore the page. A large downward event reaches Task file 20. The next small event moves the outer page. |
| [Gallery export with both destinations][old-preview-export] | [Missing preview destination][preview-missing] reports an export directory error and leaves zero bytes. [Configured preview][preview-export] writes 101 lines with ID, Market, Name and Symbol first. It starts at record 100 and ends at record 1 with the quoted name `"Oak, Inc."`. Opening detail reports 100 rows and 45 columns and shows record 100. | |

The [export service checks](table-export.md) separately exercise invalid requests before the destination opens.

## Controlled wrong observations

Change a captured result after the action and before the comparison.
Keep the setup and original inputs for each scenario.

| Observation | Temporary change |
| --- | --- |
| Focus result | Reverse whether the named control accepts focus. |
| Selection or visibility | Reverse the captured mark or presence flag for the specified record. |
| Text or order | Change a count, remove the completion word or reverse the file order. |
| Refreshed value | Return the previous value for record 1, column 7. |
| Export error | Return a message without the required error text. |
| Empty destination | Add a byte to the captured result for the missing or disabled destination. |
| CSV format and order | Change the header, record count, first identity, or quoted last record in the captured export. |
| Overwrite | Change one byte in the second capture only. |
| Viewport bounds | Report a stock viewport height of three rows. |
| Accessible selected Notes | Report the selected state as false after sorting. |
| Generated file accessible label | Report the selected row as `Task file 4` after detail opens. |
| Column and stripe geometry | Use the previous cell width after widening. |
| Context menu height | Use the previous row height after choosing size 48. |
| Row and header heights | Use a height one pixel below the captured height. |
| Independent viewports | Shift the captured stock record bounds by one pixel after the file scroll. |
| Wheel routing | Change the captured outer position after horizontal wheel input. |

## Verification

Scoped Rust formatting and source parity checks pass on the Mac.
The Rust compiler type-checks all DataTable modules against the cached desktop dependencies.
The assertion map covers 13 original tests and 108 assertion sites.
The link check passes for 36 pinned source links and 48 local links.
The registration contains 78 Local cases and 78 in-process Server cases.
Eight renderer tests each exercise both modes.

The Cargo test build uses the default profile on the Mac with an Apple silicon processor.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

Run the displayed executable with `datatable::`, `datatable_integration::` or `table_export::` and `--test-threads=1`.

| Run | Result | Time in seconds |
| --- | --- | --- |
| Before retirement | All 13 originals, 156 shared cases, eight renderer tests and three export service checks pass. Discovery lists 2,269 tests. | 312.64 |
| Controlled failures | All 156 shared cases and 22 additional shared probes detect wrong results. Eighteen renderer probes fail at their intended checks. | 305.07 |
| After retirement | All 164 replacements and three export service checks pass. Discovery removes exactly the 13 original tests and lists 2,256 tests. | 277.28 |

Before registration, the test target discovers 2,105 tests. The DataTable registration adds exactly 164 tests.
The runner checks the intended assertion in each failed execution.
The extra shared probes change specific export values or the lazy-loading completion message.
The renderer probes change the named result separately in each mode. Two probes distinguish stock row height from header height.
The restored sources match the original bytes before retirement and rebuild.
Scoped Rust formatting, the Git whitespace check, and the DataTable story check pass. The coverage check passes for all 118 stories.

Live signed Server, physical device input, browser, Apple mobile, Android, screen reader use and Kit visual comparison remain open.
The export fixture uses a memory destination. The native file chooser and an actual file destination remain open.

[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/desktop.rs
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/infra/drivers/desktop.rs
[integration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs
[file-sort]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L70
[preview]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L90
[settings]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L96
[navigation]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L108
[options]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L127
[context]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L186
[export-missing]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L208
[export]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L212
[fifty]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L234
[capacity]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L249
[independent]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L289
[preview-missing]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L297
[preview-export]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/spec.rs#L304
[viewports]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L32
[notes]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L61
[preview-a11y]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L93
[options-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L105
[context-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L132
[size-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L144
[independent-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L175
[wheel-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs#L199
[old-enter]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L19-L24
[old-selected]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L49-L65
[old-file-sort]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L68-L108
[old-file-wheel]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L109-L140
[old-preview]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L143-L158
[old-toolbar]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L161-L178
[old-navigation]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186-L212
[old-options-focus]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215-L235
[old-options-render]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L236-L261
[old-context]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264-L276
[old-lazy]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L277-L288
[old-export-missing]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L291-L347
[old-export]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L350-L380
[old-fifty]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383-L410
[old-capacity]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L413-L467
[old-independent]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L470-L494
[old-wheel-edges]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L497-L566
[old-preview-export]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L569-L604
