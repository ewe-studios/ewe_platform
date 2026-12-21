# DataTable desktop review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [checklist](../explorer-coverage/05-collections.md#datatable).
The [desktop plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) covers the [row story](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/STORY.md).
The [reference audit](learnings.md) describes the stock table and the causes of the failures.

The shared macOS runner uses a simulated desktop in the assigned worktree.
Local mode runs actions on the device. Signed Server mode sends signed view state to the service.
The tests use a memory destination for comma-separated values (CSV). They do not create user files.
The shared log directory is `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

## Reproduction and corrections

| Log | Result |
| --- | --- |
| `reference-followup-next-panels-checkpoint.log` | Seven DataTable checks fail. The summary shows 3, Load more rows remains active and the stock controls are missing. |
| `reference-followup-next-panels-verification.log` | Eight of nine DataTable checks pass. The file list and the existing collection check still report one batch. |
| `reference-followup-datatable-expanded-verification.log` | Matching the stock viewport to four rows leaves both failures unchanged. |
| `reference-followup-radio-badge-datatable-priority.log` | Direct offsets pass. Lines 948 and 965 show the file viewport moving from 284 to 124 pixels. |
| `reference-followup-datatable-wheel-red.log` | A horizontal wheel event moves the first row off screen. |
| `reference-followup-datatable-wheel-green.log` | Both loading checks pass. The edge test requests a scroll handle that the outer page does not have. |
| `reference-followup-datatable-wheel-edge-retry.log` | All four checks pass with wheel input. They cover both loading paths, both edges and horizontal Calendar scrolling. |
| `reference-followup-datatable-export-red.log` | Preview export fails to report a missing local directory. |
| `reference-followup-datatable-export-green.log` | The preview check passes with and without a destination in both modes. |

## Shared verification

The working tree uses `780e694a2` as a reference revision for this review.
The binary fingerprint is `1134194eace31ead14c1f1b11cb3224a1d3e054c43823622248dadbb35282973`.
The shared runner records the full group in `reference-followup-datatable-broad-final-linked.log`.

Lines 3 and 4 record two collection passes. Lines 5 through 18 record fourteen DataTable passes.
Line 20 records 16 passes, zero failures, zero ignored tests and 176 excluded tests in 197.37 seconds.
The separate Calendar and wheel run records four passes, zero failures and zero ignored tests in 74.14 seconds.
The runner uses the same DataTable source for the focused gallery pass and the final group.
The following table maps the cases to their assertions.
The prior invalid-input check called the writer directly. Its [historical source](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383-L393) is retained for review.
The current [export checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs) isolate unknown and oversized requests and include a valid-output control.
All other DataTable checks use both delivery modes.

| Test | Evidence |
| --- | --- |
| [File selection and loading](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L68) | A pointer selects Notes. Sorting moves the same selected key. Guide appears once. Reset restores loading. |
| [Preview and Back](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L143) | The narrow preview and detail preserve Task file 3 and its full label. |
| [Toolbar](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L161) | Size, header height, row count and new columns preserve the selected record. |
| [Go To](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186) | Top, bottom, both cell coordinates, loop selection and Clear Selection use the expected targets. |
| [Options](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215) | The check measures column width and order. It checks disabled commands, selection, headers, stripes, refresh and loading. |
| [Row menu and batches](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264) | Secondary click and keyboard actions reach the same row. Five batches add 200 rows each. The next request keeps 6,000 rows. |
| [Missing destination](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L291) | A missing export directory reports an error. |
| [Detail export](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L350) | The writer emits 100 ordered records and a header. It quotes a comma and rejects a second write. |
| [Unknown export](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L63) | An unknown request does not create a destination or write bytes. |
| [Oversized export](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L70) | A request above the row limit does not create a destination or write bytes. |
| [Valid export control](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs#L80) | A valid 100-row request creates once and writes the header and expected rows. |
| [Return to row 50](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L383) | After a return, Down selects 51. In reverse order, Down from 51 selects 50. |
| [Setting choices](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L413) | The test measures all five sizes and three header settings. It checks counts through one million rows and 32 extra columns. |
| [Two viewports](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L470) | Moving one list keeps the other list at its previous position. |
| [Wheel and edges](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L497) | Horizontal motion leaves the rows still. Vertical movements of 56 and 1,024 pixels test both edges. |
| [Gallery export](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L569) | The preview needs the same destination as the detail. Its output and detail share the reverse order. |
| [Original collection regressions](https://github.com/ewe-studios/ewe_platform/blob/d2fc40b41856a0af9963691270b9556cbbcd16a3/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collection_viewports.rs) | The two checks exercise loading, row restoration, scrolling, search and file actions. See the [replacement checks](../explorer-test-migration/collection-viewports.md). |

## 16 December 2026

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the DataTable test migration.
The [assertion map](../explorer-test-migration/datatable.md) links the original desktop checks to the shared examples and renderer checks.
The migration defines 78 scenarios for each simulated desktop delivery mode and eight renderer checks.
Scoped Rust formatting, type, source parity and link checks pass on the Mac.
All 13 original checks, 164 replacements, and three export service checks pass in the same Cargo test build on macOS.
Each shared case and renderer mode fails at its intended check when the captured result changes.
The final build passes all replacements and the export service checks after the 13 originals retire.
The [verification record](../explorer-test-migration/datatable.md#verification) lists the results and discovery counts.

## Open checks

- [ ] Compare both widths with the [Kit table](../../design/explorer-review/reference/light/20-datatable.jpg). Record missing theme evidence separately.
- [ ] Check spoken announcements, ellipsis, group spans, right and left fixed columns and stock cell labels with a screen reader.
- [ ] Check measured column fitting, pointer dragging, symbol and change sorting, double clicks and all context size choices.
- [ ] Compare timed refresh, loading indicators, generated quote colors, numeric precision and export of the largest data set.
- [ ] Verify an actual file destination and the native file chooser workflow. The current launcher uses a configured directory.
- [ ] Verify other desktop systems, mobile hosts and the browser separately.
