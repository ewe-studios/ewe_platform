# List comparison with GPUI Kit

Source review on macOS, 16 December 2026. The Explorer detail and card preview differ from the Kit example.
The Kit revision is `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. The Explorer revision is `cfc1094ec623a650d6c42ec79a2a01de7bfd40cb`. [Issue 2575, severity high][issue]

The Explorer column describes the pinned revision only. The current List panel has grouped rows and menus. Runtime comparison remains open.

## Data and layout

The light image shows two adjacent menus at the upper right. Search is inside the top of one bordered list.
The rows sit below folder icons and industry names. The section count sits below the rows.
A name fills each row's left side. Price and signed percentage occupy separate columns on the right.
The row uses green or red for positive or negative change. Zero uses the default text color.
Kit deliberately reports zero rows for section indices 0, 2 and 3. Their headings and counts stay hidden.
The sample company names, industries, values and group sizes vary between runs.
Kit computes change as (last price minus prior close) divided by prior close.
It formats that ratio as two decimal places with a percent suffix. It applies no scaling and adds no plus sign.
The last price shows two decimal places. The prior close supplies the calculation and stays out of the visible row.
Use the same fields with known values in tests. Include enough rows for every scroll target.
[Kit light image][image] · [Company row][kit-row] · [Section layout][kit-section] · [Price format][kit-format] · [Data][kit-data]

Explorer renders a label, one Go to item 50 button and five flat rows. A selection report sits above the rows.
The `List` component supports named rows, case-independent filtering, selection and an optional viewport.
The panel never binds that viewport. It defines no industry sections, counts or price columns.
The same renderer produces the card preview with prefixed identifiers.
An uncommitted Android draft adds a height to the card preview list. It is outside this committed source comparison.
[Explorer detail and preview dispatch][explorer-dispatch] · [List panel][explorer-panel] · [List component][explorer-list]

## Scroll and options

| Kit control | Reference result | Explorer source result |
| --- | --- | --- |
| Top | Move scroll position to zero. | Reset sample clears the query and selection. It rebuilds the slice from Item 1. |
| Selected | Scroll to the selected row. Without a selection, keep position. | No control. |
| Section 5, Row 1 | Center the row at zero-based section 5 and row 1. | The button clears the query, selects Item 50 and replaces the row slice. |
| Bottom | Scroll to the last row of the final section. | No control. |
| Selectable | Stop pointer and arrow selection when clear. | Row taps always offer selection. |
| Searchable | Show or hide the search input. | Search always appears. |
| Loading | Replace rows with the loading skeleton. Keep the search input if enabled. | No loading state. |
| Lazy Load | Near the end, wait one second and append 200 records. Apply the current query to the new set. Stop during loading. Stop after the first batch that reaches or exceeds 6,000 records. The last batch ends at 6,100. | No incremental load. |
| Draggable | Show the dragged name and insert at the indicated gap. | No drag mode or drop target. |

Kit tests proximity with the visible end and a threshold of 150 list entries. Entries include headers and footers.
Use a fixture with enough entries to exercise both sides of the threshold.
The target label names the source indices. Section 5 has one visible row in the captured random dataset.
If a target row is absent, the cache returns no position. The request then leaves the scroll position alone.
[Kit menus and actions][kit-toolbar] · [Index path][kit-index] · [Scroll lookup][kit-scroll] · [Cache lookup][kit-cache] · [Loading view][kit-loading] · [Load threshold and task][kit-load-task] · [Story load guard and append][kit-load] · [Explorer actions][explorer-actions]

## Selection, search, drag and refresh

- Search trims the input and compares company names without case. With selection enabled, the first match becomes selected. With no match, selection clears and the empty state appears. Explorer filters numbered labels and clears selection on every query. [Kit name search][kit-search] · [Kit search input][kit-search-input] · [Kit search selection][kit-search-state] · [Explorer search][explorer-search]
- Arrow selection skips empty groups and wraps. A row click confirms the row. Enter confirms the current row. Escape clears selection when the default reset option applies and emits Cancel. Right-click marks a separate row and an outside click clears that mark. Explorer routes row choices through the numeric selection field. It has no List confirmation, cancellation or secondary row state. [Kit selection and cancellation][kit-select] · [Kit row interaction][kit-hit] · [Kit wrap][kit-cache] · [Explorer row action][explorer-row]
- Drag position comes from the pointer above or below a target row's center. Adjacent gaps do not move the row. A blue line marks the insertion gap. The valid drop moves the company and marks its new index in the story delegate. A new drag clears a stale target from an outside release. [Kit drag input][kit-drag] · [Kit gap marker][kit-row] · [Kit move result][kit-move]
- The story starts with 100 generated records. A background update replaces financial values and keeps company names and industry names. The source rebuilds the groups with an empty query for this initial refresh. Explorer builds static numbered labels. [Kit refresh][kit-refresh] · [Explorer row fixture][explorer-panel]

## Correction and proof

### Assertion depth

Use fixed expected values written before the test reads the component.
Provide records in more than one industry with names that expose case matching and order.
Check the exact ordered heading text, record names, price text, change text and section count.
Check that hidden and unmatched sections have no heading, rows or count in the captured viewport.
For example, prices 120.00 and 75.00 with prior closes 100.00 produce `0.20%` in green and `-0.25%` in red.
Include one unchanged value with `0.00%` and the default color.
Use a before and after snapshot for search, lazy load, drag and refresh.
Check that changed values and each unchanged value match the expected state after the action.
Compare the exact new and old record order, count and stable selection separately from the row geometry.
Prove that labels fit and that the first row and count lie below their heading.
Test that replacing the returned value, section count, order or bounds fails at the correct assertion.
The current named-row assertion can pass when the row is clipped or when its content is wrong.
The frame summary can pass with no heading, price, percentage or section count.
The unmatched search check has no positive company-name match and checks a flat label and selection report.
[Viewport scenario][test-spec] · [Viewport driver][test-driver] · [Frame test][test-frame]

### Correction

1. Add a bounded, grouped list with named rows, headers, counts and a distinct selected state.
2. Bind the two menus and retain the query and selected identity when Go To scrolls.
3. Cover filtering, focus, confirmation, cancellation, loading, demand loading, drag and refresh through the visible controls.
4. Prove viewport bounds for all four scroll actions, including an absent-target case.
5. Compare the detail and card preview at the reference width. Capture light and dark appearances.
6. Run the approved checks through Local and Server. Check the separate platform requirements in the feature plans.

The current viewport driver tests whether Item 50 has named bounds. It does not compare those bounds with a List viewport.
The frame test expects the selected report to change to Item 50. It proves the current action and misses the reference behavior.
Live Explorer interaction, dark List appearance and renderer results remain open. The stored Kit List capture is light only.
[Viewport scenario][test-spec] · [Viewport driver][test-driver] · [Frame test][test-frame] · [Story feature](../../features/03-story.md) · [Story plan](../../plans/03-story.md)

[image]: ../../../../design/explorer-review/reference/light/41-list.jpg
[issue]: https://github.com/ewe-studios/ewe_platform/issues/2575
[kit-format]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L34-L55
[kit-row]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L152-L229
[kit-section]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L341-L436
[kit-data]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L683-L697
[kit-toolbar]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L705-L812
[kit-index]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/index_path.rs#L7-L55
[kit-scroll]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L784-L792
[kit-cache]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/cache.rs#L102-L167
[kit-loading]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L794-L875
[kit-load-task]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L449-L474
[kit-load]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L529-L565
[kit-search]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L246-L271
[kit-search-input]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L322-L337
[kit-search-state]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L396-L446
[kit-select]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L481-L555
[kit-hit]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/list.rs#L606-L658
[kit-drag]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L438-L519
[kit-move]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L290-L338
[kit-refresh]: https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L596-L658
[explorer-dispatch]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/src/panels/mod.rs#L252-L313
[explorer-actions]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/src/panels/collections.rs#L144-L151
[explorer-search]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/src/panels/collections.rs#L280-L306
[explorer-row]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/src/panels/collections.rs#L347-L357
[explorer-panel]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/src/panels/collections.rs#L691-L729
[explorer-list]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/src/components/collections.rs#L234-L328
[test-spec]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/spec.rs#L111-L127
[test-driver]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/tests/infra/simulated_collection_viewports.rs#L110-L118
[test-frame]: https://github.com/ewe-studios/ewe_platform/blob/cfc1094ec623a650d6c42ec79a2a01de7bfd40cb/backends/foundation_ui/examples/component_explorer/tests/integration/panels/collections.rs#L37-L39
