# DataTable — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [DataTableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L86). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314).

## Verbs (actions)

- Choose “Cell 5:3” from Go To.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The target cell enters the viewport.

## Invariants

- Scrolling leaves the column order unchanged.

## Scenarios

```gherkin
Rule: The target cell enters the viewport

  Scenario: The target cell enters the viewport
    Given The full data set includes the target cell
    When I choose “Cell 5:3” from Go To
    Then The target cell enters the viewport
```

```gherkin
Rule: The cell selection mark disappears

  Scenario: The cell selection mark disappears
    Given The Options menu is open and a cell is selected
    When I choose Clear Selection
    Then The cell selection mark disappears
```

## Gallery acceptance checks

- **Toolbar settings**. Compare the sizes and record dimensions with the toolbar labels below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
- **Table options**. Exercise each selection, column and data option below independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Go To and export**. Verify the four scroll targets and compare the export contents with the current rows. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
- **Control size**. Choose a different size and compare the row density. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
- **Header height**. Change the header height and verify the header bounds. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1494-L1517)
- **Row count**. Change the row count and check the resulting data length. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1518-L1543)
- **Extra columns**. Add extra columns and check the resulting header count. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1544-L1576)
- **Loop selection**. Move past the last selectable row with looping enabled. Verify selection wraps. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column resize**. Drag a column divider and check the corresponding width. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column order**. Move one header and check that its column cells follow it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Sorting**. Sort the ID column in descending order and check the visible order. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column selection**. Select a column and check its header and selection indication. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Row selection**. Select a row and check its selection indication. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Cell selection**. Select a cell and check the indication at its row and column intersection. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Row headers**. Enable row headers and inspect the row header column. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Fixed columns**. Scroll horizontally and verify the fixed columns stay visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Striped rows**. Enable stripes and compare adjacent row fills. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Loading**. Enable Loading and check the loading display. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Lazy load**. Scroll to the end with Lazy Load enabled and check that more rows appear. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Refresh data**. Enable Refresh Data and observe the resulting data update. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Group headers**. Enable group headers and check that the headings identify their groups. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Clear selection**. Clear Selection and check that the previous selection mark disappears. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Go to top**. Choose Top and check that the first row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to bottom**. Choose Bottom and check that the last row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to cell 5,3**. Choose Cell 5:3 and check the target is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to cell 10,7**. Choose Cell 10:7 and check the target is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Export CSV**. Choose Export CSV and compare the header and record values in the saved comma-separated values file. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1662)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Sortable headers | ChevronsUpDown marks an unsorted sortable column. SortAscending and SortDescending identify the active direction. Keep row selection separate. |
| Empty table | The default empty delegate centers Inbox. Verify the active delegate before applying that default. |

### Light · Stock table, column headers, rows and totals footer

[![Light · Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/light/20-datatable.jpg)](../../../design/explorer-review/reference/light/20-datatable.jpg)

### Dark · Stock table, column headers, rows and totals footer

[![Dark · Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/dark/20-datatable.jpg)](../../../design/explorer-review/reference/dark/20-datatable.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
