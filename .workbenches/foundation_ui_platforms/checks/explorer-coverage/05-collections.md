[Coverage index](README.md)

# 05 Find a row in a long list

[Story](../../stories/05-inspect/STORY.md) · [Catalog outcomes](../../stories/05-inspect/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](../../stories/05-inspect/features/01-outcome.md) · [Plan 01-outcome](../../stories/05-inspect/plans/01-outcome.md)

Existing evidence is available in the [family headless checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509). Match each assertion to a row before closing it.

## Panels

[DataTable](#datatable) · [Empty](#empty) · [List](#list) · [Pagination](#pagination) · [Scrollbar](#scrollbar) · [Table](#table) · [Tree](#tree) · [VirtualList](#virtuallist)

### DataTable

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L86) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L52).

Catalog outcome. Sort a selected row into a different position → same key remains selected. Scroll into the next batch → rows append once.

**Source audit complete.** Fourteen DataTable checks and two collection checks pass on the simulated macOS desktop.
The [reference findings](../desktop-datatable-review/learnings.md#pinned-reference-audit) identify the settings, data and actions.
The [desktop results](../desktop-datatable-review/progress.md#shared-verification) distinguish command checks from visual comparisons.
Local mode runs on the device. Signed Server mode sends signed view state to the service.
Export writes comma-separated values (CSV) to a client destination. Tests use a file in memory.

- [x] [Selected key and next batch](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L68). Sort Notes, load Guide once and keep the same accessible row selected. Reset enables loading again.
- [x] [Nested wheel input](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L510). Ignore horizontal motion. Keep the page still while rows move. Pass outward motion at both edges.
- [x] [Context commands](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264). Secondary click changes size. Shift and F10 open actions for the focused row.
- [x] [Preview and detail export](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L582). Require a destination and keep the chosen order across views.
- [ ] Compare the complete [stock fixture](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L87-L329), change colors and numeric formats.
- [ ] Check [column fitting](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L507-L575), [two levels of groups](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L576-L669) and pinned columns.
- [ ] Check every [context size](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L694-L712), double clicks and alternate sort keys.
- [ ] Compare [timed updates](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1066-L1118) and the [visible range and loading indicators](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1680-L1710) with the reference.

The following groups stay open for visual and spoken checks. The marked steps cover desktop behavior only.

- [ ] **Reference behavior.** Toolbar controls set size, header height, row count, and extra columns. Exercise the applicable controls and assert the described result. [data_table_story.rs:1464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
- [ ] **Reference behavior.** Options cover wraparound selection, column resize and order, sorting, and column, row, and cell selection. They also cover row headers, fixed columns, stripes, loading, lazy loading, refresh, group headers, and clearing selection. Exercise the applicable controls and assert the described result. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
- [ ] **Reference behavior.** Go To scrolls to the top, bottom, or cells (5, 3) and (10, 7). Export CSV exports the data. Exercise the applicable controls and assert the described result. [data_table_story.rs:1654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
- [ ] **Control size.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L426). Change this setting while a record is selected. Verify the new table structure. [data_table_story.rs:1464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
  - [x] Measure five row heights with the first key selected.
- [ ] **Header height.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L426). Change this setting while a record is selected. Verify the new table structure. [data_table_story.rs:1464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
  - [x] Measure the default height and the 40 and 48 pixel choices.
- [ ] **Row count.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L426). Change this setting while a record is selected. Verify the new table structure. [data_table_story.rs:1464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
  - [x] Keep the first key through all five counts. The million-row table leaves row 20 outside the first window.
- [ ] **Extra columns.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L426). Change this setting while a record is selected. Verify the new table structure. [data_table_story.rs:1464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
  - [x] Check totals after adding 4, 8, 16 and 32 columns. Remove them and check the original total.
- [ ] **Loop selection.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Up stays on the first row by default. With looping, Up selects the last row.
- [ ] **Column resize.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Disable and enable resizing. Increase the width of the Market cell.
- [ ] **Column order.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Disable and enable movement. Move Market after Name and check both the cell position and the exported headings.
- [ ] **Sorting.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L396). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Select file Notes with the pointer. Sort by title. In the stock table, check Down from 51 in reverse order.
- [ ] **Column selection.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Disable and enable column selection. Check the selected control.
- [ ] **Row selection.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L161). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Select the first stock record and keep its key through setting changes.
- [ ] **Cell selection.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Disable and enable cell selection. Select the first market cell.
- [ ] **Row headers.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Show the first row number.
- [ ] **Fixed columns.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Turn off fixed columns and advance one page. Price leaves the window.
- [ ] **Striped rows.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Check the second row marker after enabling stripes.
- [ ] **Loading.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Hide the rows and disable export. Restore the rows when loading ends.
- [ ] **Lazy load.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L264). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Add five stock batches through 6,000 rows. Return to the end without another append.
- [ ] **Refresh data.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Enable refresh and check that the visible Turnover value changes.
- [ ] **Group headers.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L215). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Hide the group labels.
- [ ] **Clear selection.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Exercise this option. Check the rendered table and named action where applicable. [data_table_story.rs:1577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577)
  - [x] Clear the selected final row after wraparound.
- [ ] **Go to top.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Use the named command and verify the target scroll position. [data_table_story.rs:1654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
  - [x] Check that the first row returns to the window.
- [ ] **Go to bottom.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Use the named command and verify the target scroll position. [data_table_story.rs:1654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
  - [x] Check that the last row enters the window.
- [ ] **Go to cell 5,3.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Use the named command and verify the target scroll position. [data_table_story.rs:1654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
  - [x] Show and select the cell for record 6 and column index 3.
- [ ] **Go to cell 10,7.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L186). Use the named command and verify the target scroll position. [data_table_story.rs:1654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
  - [x] Show and select the cell for record 11 and column index 7.
- [ ] **Export CSV.** [Desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L350). Export the visible data model and verify the file contents in a test fixture. [data_table_story.rs:1662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1662)
  - [x] Verify 100 ordered records, header order, quoting and refusal to overwrite a file in memory.

- [x] **Panel-level audit.** The [source table](../desktop-datatable-review/learnings.md#pinned-reference-audit) covers the generators, row menu, loading rules, footer and export.
  - Start at the stock data source. [data_table_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L87)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Empty

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L95) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L79) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L53).

Catalog outcome. Enter a query with no match → No projects found appears. Activate Clear search → the reset state appears.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L91-L172)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [empty_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L114)
    - `with_variant(EmptyMediaVariant::Icon)`. [empty_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L129)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Reset example` [empty_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L115) · `Create project` [empty_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L147) · `Import sample` [empty_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L156)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [empty_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L98) · dynamic-label-or-id (3) [empty_story.rs:125](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L125)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L116)
- [ ] **Outline** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L175-L209)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(EmptyMediaVariant::Icon)`. [empty_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L184)
    - `outline()`. [empty_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L197)
    - `small()`. [empty_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L198)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Upload files…` [empty_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L199) · `Upload files` [empty_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L202)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L180)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L200)
- [ ] **Background** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:212](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L212-L243)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(EmptyMediaVariant::Icon)`. [empty_story.rs:222](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L222)
    - `outline()`. [empty_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L235)
    - `icon(Icon::new(IconName::RotateCw))`. [empty_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L236)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Refresh` [empty_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L237)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:218](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L218)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L238)
- [ ] **Avatar** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:246](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L246-L280)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [empty_story.rs:269](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L269)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Leave a message…` [empty_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L270) · `Message Alex` [empty_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L273)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:250](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L250)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L271)
- [ ] **Avatar group** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:283](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L283-L319)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [empty_story.rs:307](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L307)
    - `icon(Icon::new(IconName::Plus))`. [empty_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L308)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Invite members…` [empty_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L309) · `Invite members` [empty_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L312)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:287](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L287)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:310](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L310)
- [ ] **Search** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L322-L377)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `prefix(Icon::new(IconName::Search).size_4())`. [empty_story.rs:328](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L328)
    - `outline()`. [empty_story.rs:350](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L350)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Clear search` [empty_story.rs:351](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L351)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [empty_story.rs:336](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L336) · dynamic-label-or-id (3) [empty_story.rs:340](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L340)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:352](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L352)
- [ ] **Custom content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:380](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L380-L415)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `prefix(Icon::new(IconName::Search).size_4())`. [empty_story.rs:397](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L397)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:384](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L384)
- [ ] **Constrained layout** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [empty_story.rs:418](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L418-L457)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(EmptyMediaVariant::Icon)`. [empty_story.rs:435](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L435)
    - `outline()`. [empty_story.rs:446](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L446)
    - `small()`. [empty_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L447)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `添加文件…` [empty_story.rs:448](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L448) · `添加文件` [empty_story.rs:451](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L451)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:430](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L430)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [empty_story.rs:449](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L449)
- [ ] **Minimal** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [empty_story.rs:460](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L460-L471)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [empty_story.rs:463](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L463)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [empty_story.rs:82](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L82)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### List

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L107) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L705) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L54).

Catalog outcome. Choose a Go To item → its row is shown. Search for a missing value → an empty result has no selection.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** Scroll targets are Top, Selected, Section 5 Row 1, and Bottom. Exercise the applicable controls and assert the described result. [list_story.rs:777](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- [ ] **Reference behavior.** Options toggle selectable, searchable, loading, lazy load, and draggable behavior. Exercise the applicable controls and assert the described result. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- [ ] **Top.** Use this command and verify the visible target. [list_story.rs:777](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- [ ] **Selected.** Use this command and verify the visible target. [list_story.rs:777](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- [ ] **Section 5 Row 1.** Use this command and verify the visible target. [list_story.rs:777](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- [ ] **Bottom.** Use this command and verify the visible target. [list_story.rs:777](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- [ ] **Selectable.** Change this setting and exercise the affected list behavior. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- [ ] **Searchable.** Change this setting and exercise the affected list behavior. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- [ ] **Loading.** Change this setting and exercise the affected list behavior. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- [ ] **Lazy load.** Change this setting and exercise the affected list behavior. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- [ ] **Draggable.** Change this setting and exercise the affected list behavior. [list_story.rs:792](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Pagination

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L117) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L49) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L55).

Catalog outcome. Select a different page in the large result set → selected page changes once. Click a disabled control → page four stays selected.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [pagination_story.rs:61](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L61-L75)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [pagination_story.rs:65](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L65)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [pagination_story.rs:66](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L66)
- [ ] **Visible Pages** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [pagination_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L78-L97)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [pagination_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L87)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [pagination_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L88)
- [ ] **Compact Style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [pagination_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L100-L114)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [pagination_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L105)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [pagination_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L106)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [pagination_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L117-L124)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [pagination_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L121)
    - `disabled(true)`. [pagination_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L122)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [pagination_story.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L123)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Scrollbar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L125) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L110) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L56).

Catalog outcome. Choose Wide → horizontal scrolling reveals clipped columns. Change placement → the bar moves while the item order stays.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The example has four corner placements. Select a corner to change the scrollbars. Exercise the applicable controls and assert the described result. [scrollbar_story.rs:33](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- [ ] **Reference behavior.** Four datasets are Standard, Wide, Stress, and Short. A uniform list draws the visible range. Exercise the applicable controls and assert the described result. [scrollbar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- [ ] **Top left.** Move the scrollbar to this corner. Keep the same logical content position. [scrollbar_story.rs:33](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- [ ] **Top right.** Move the scrollbar to this corner. Keep the same logical content position. [scrollbar_story.rs:33](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- [ ] **Bottom left.** Move the scrollbar to this corner. Keep the same logical content position. [scrollbar_story.rs:33](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- [ ] **Bottom right.** Move the scrollbar to this corner. Keep the same logical content position. [scrollbar_story.rs:33](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- [ ] **Standard.** Select this dataset and verify the available scrolling range. [scrollbar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- [ ] **Wide.** Select this dataset and verify the available scrolling range. [scrollbar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- [ ] **Stress.** Select this dataset and verify the available scrolling range. [scrollbar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- [ ] **Short.** Select this dataset and verify the available scrolling range. [scrollbar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 3 candidate sites. [scrollbar_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L133)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Table

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L141) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L64) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L57).

Catalog outcome. Inspect Status → it spans two columns. Change table style → its caption and header associations remain.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [table_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L98-L134)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [table_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L100)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [table_story.rs:110](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L110)
- [ ] **Bordered** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [table_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L137-L171)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [table_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L139)
    - `rounded(cx.theme().radius)`. [table_story.rs:142](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L142)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [table_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L153)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Tree

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L150) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L215) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L58).

Catalog outcome. Open a folder, select a file and invoke its menu → actions refer to that file. Collapse the folder → the file leaves the visible list.

**Desktop behavior verified.** Eleven [headless checks](../desktop-tree-review/progress.md) pass on macOS in Local and signed Server modes.
The [tests](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tree_review.rs) check the detail and preview, folder and file targets, keyboard focus, pointer input and accessible roles.
The sample reports the chosen command and target. It leaves files and the clipboard unchanged.
The [source audit](../desktop-tree-review/learnings.md#pinned-reference-audit) covers the panel and its helpers.
[Final verification](../desktop-tree-review/progress.md#final-shared-verification) covers arrow navigation, command counts, focus return and Back.
Screen reader checks, visual comparisons and fixture differences remain open.

- [ ] **File tree** (Visual checks pending). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tree_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L253-L336)
  - [x] **Source-setting audit.** The [row and frame notes](../desktop-tree-review/learnings.md#row-and-frame) identify the rounded surfaces and secondary path.
    - `rounded(cx.theme().radius)` (2 sites). [tree_story.rs:279](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L279)
    - `secondary(item.id.clone())`. [tree_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L333)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Open` (`menu`). [tree_story.rs:302](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L302)
    - [ ] `Rename` (`menu`). [tree_story.rs:303](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L303)
    - [ ] `Copy` (`submenu`). [tree_story.rs:304](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L304)
    - [ ] `Name` (`menu`). [tree_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L305)
    - [ ] `Path` (`menu`). [tree_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L306)
    - [ ] `Delete` (`menu`). [tree_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L309)
  - [x] **Helper and data audit.** The [inventory](../desktop-tree-review/learnings.md#pinned-reference-audit) separates the desktop loader, browser fixture, row icons and conditional commands.
    - dynamic-label-or-id (1) [tree_story.rs:268](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L268) · option-or-generator (3) [tree_story.rs:302](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L302)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tree_story.rs:288](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L288)

- [x] **Panel source inventory.** The [audit](../desktop-tree-review/learnings.md#pinned-reference-audit) traces the six candidate sites from [line 117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L117) through the toolbar and panel.
- [ ] **Data.** Check empty loading, nested folders, exclusions and folder-first ordering. Explorer uses two fixed roots and one child. [Loader](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L81-L155)
- [ ] **Select Item.** Check the outlined button with no roots and with several roots. It chooses one loaded root. [Toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L238-L251)
- [ ] **Shortcut.** Enter selects a new row and requests Rename on the selected row. Verify the shortcut instructions in a capture. [Binding](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L25-L30)
- [ ] **Row input.** Check folder click, drag cancellation and separate right-click highlighting. [Base input](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/tree.rs#L498-L542)
- [ ] **Folder menu.** The folder excludes Open. Check the rendered menu against the reference. [Menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L300-L310)
- [ ] **Menu navigation.** Arrow navigation through Copy passes. Compare the divider and focused items in a capture. [Component checks](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tree.rs#L207-L260)
- [ ] **Appearance.** Compare the instructions, three icon states, depth spacing, rounded rows and focus border. [Layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L253-L319)
- [ ] **Selection details.** The index and path appear below the rows. Compare secondary text styling. [Readout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L321-L334)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### VirtualList

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L151) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L200) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L59).

Catalog outcome. Press Row 50, then Top → each range contains the requested row. The Foundation selection returns to the same key after the jump.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** Four datasets are Standard, Wide, Stress, and Short. Scroll axes are Both, Vertical, and Horizontal. Exercise the applicable controls and assert the described result. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- [ ] **Reference behavior.** Scroll targets are Top, Row 50, Center 25, and Bottom. Exercise the applicable controls and assert the described result. [virtual_list_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- [ ] **Standard.** Select this dataset and verify the rendered range and viewport. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- [ ] **Wide.** Select this dataset and verify the rendered range and viewport. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- [ ] **Stress.** Select this dataset and verify the rendered range and viewport. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- [ ] **Short.** Select this dataset and verify the rendered range and viewport. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- [ ] **Both.** Apply this axis and verify permitted scrolling. [virtual_list_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- [ ] **Vertical.** Apply this axis and verify permitted scrolling. [virtual_list_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- [ ] **Horizontal.** Apply this axis and verify permitted scrolling. [virtual_list_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- [ ] **Top.** Run this scroll command and check the visible position. [virtual_list_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- [ ] **Row 50.** Run this scroll command and check the visible position. [virtual_list_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- [ ] **Center 25.** Run this scroll command and check the visible position. [virtual_list_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- [ ] **Bottom.** Run this scroll command and check the visible position. [virtual_list_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 7 candidate sites. [virtual_list_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **collection-long.** Reach row 50 and select it. Keep visible and accessible selection through a viewport change. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/collection.rs#L71)
- [ ] **collection-empty.** Apply a filter with no matches. Provide recovery and restore usable selection when cleared. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/collection.rs#L77)
- [ ] **collection-insert.** Insert a row before the selection. Keep the same logical row selected. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/collection.rs#L83)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
