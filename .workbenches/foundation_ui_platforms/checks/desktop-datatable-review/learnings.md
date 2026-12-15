# DataTable desktop findings

The [catalog](../explorer-coverage/05-collections.md#datatable) asks whether the same record stays selected after sorting and loading.
A key identifies one record. Its position can change. A viewport is the visible part of a long table.
The [tests](https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs) check the row key, position, accessible state and number of batches.

## Pinned reference audit

The [gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L86) opens one [stock table](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314-L1712).
Its toolbar, row actions and status strip form one example.
The following links use the same revision as the checklist.

| Source | What changes |
| --- | --- |
| [Data and generators](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L87-L329) | The example samples 414 [counters](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/counters.json). Large sets reuse stock values and assign distinct identifiers. |
| [Columns](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L330-L456) | Four columns stay left. Price stays right. Extra columns appear before Price. |
| [Formatting and width](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L457-L575) | Values use alignment, padding, color and short numbers. The width calculation uses measured labels. |
| [Groups](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L576-L693) | Two header rows cover the visible columns. The ranking group grows for extra columns. |
| [Row actions and labels](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L694-L803) | Secondary click opens a row command and five size choices. Generated cells show two dashes. |
| [Order and sort](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L804-L851) | Source columns can move. The sort handler compares identifiers, symbols and changes. Other branches can restore identifier order. |
| [More rows](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L852-L909) | The last 150 rows trigger a request. A pending request blocks another. A batch adds 200 rows. Loading ends at 6,000. |
| [Cell values](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L910-L1037) | The writer uses numeric values with more precision than some display labels. |
| [Initial state](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1066-L1218) | The table starts with 5,000 rows. Refresh changes a subset of the first 2,000 rows every 33 milliseconds. |
| [Events and export](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1219-L1313) | Events include double clicks and right clicks. Export writes ordered headings and rows in batches as comma-separated values (CSV). |
| [Actions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314-L1463) | A row count change replaces the data. Top and Bottom scroll. The two cell commands also select their targets. |
| [Settings](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464-L1576) | Five sizes, three header heights, five row counts and five extra column counts change the table. |
| [Options and commands](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1667) | Fourteen switches control interaction, appearance and data. Separate commands clear selection, navigate and export. |
| [Status strip](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1668-L1712) | The footer shows totals, visible ranges, selected cell, loading and completion. |

## What the failures show

- [Issue 2470](https://github.com/ewe-studios/ewe_platform/issues/2470) concerns the selected file name.
  The summary used only the numeric key suffix. The corrected summary uses the translated row label.
- [Issue 2471](https://github.com/ewe-studios/ewe_platform/issues/2471) concerns Load more rows.
  A completed table still accepted focus. The control now uses the same completion state as the row generator.
- [Issue 2480](https://github.com/ewe-studios/ewe_platform/issues/2480) concerns nested scrolling.
  Aligning the stock range with its four displayed rows did not fix file loading.
  Direct offsets worked in both modes. The first wheel event delivered rows 5 through 9 and moved the parent by 160 pixels.
  The file center moved from 335 to 175 pixels. The parent started at 206 pixels. Later events missed the file list.
  The [desktop host](../../../../backends/foundation_ui_native/src/desktop/host.rs) compares the old and new positions within the available range.
  It stops the event when the rows move. At an edge, the next outward movement reaches the parent.
- [Issue 2484](https://github.com/ewe-studios/ewe_platform/issues/2484) concerns preview export.
  The gallery adds the prefix `gallery-` to names. Both names now use the same [destination check](../../../../backends/foundation_ui/examples/component_explorer/src/table_export.rs).
  A successful action permits the desktop client to stream the ordered data to its configured destination.
  The server never chooses a path. The desktop launcher requires `EWE_EXPLORER_EXPORT_DIR` and creates `stocks.csv` only if absent.

## What still differs

The [stock sample](../../../../backends/foundation_ui/examples/component_explorer/src/panels/collections/stock.rs) calculates repeatable values for four companies.
It displays columns in pages. Named controls resize and move columns. The sample sorts by identifier.
Refresh changes values on activation. The sample appends batches without a timed network delay.
The [progress record](progress.md) lists the remaining checks. A passing command check does not establish visual equivalence.

## Test migration

The shared cases replay the original preceding actions for each named trigger.
The desktop driver reads the current report, selected state, focus result, or export bytes after that trigger.
Changing one captured result before its comparison preserves the setup and checks the intended assertion.
The renderer reads exact bounds and accessible rows in both delivery modes.
The row and header probes test each height assertion independently.
The three export service checks stay in the same test target and continue to call the public service directly.
