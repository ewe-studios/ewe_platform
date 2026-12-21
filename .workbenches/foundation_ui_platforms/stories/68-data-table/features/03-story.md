# DataTable — Story

## Context

Compare one stock table with the [measured Kit sections](../checks/04-acceptance/visuals.md).
Use the [27 gallery cases](#scenarios) in both delivery modes.

The gallery registers [DataTableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L86). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314).

## Verbs (actions)

- Choose “Cell 5:3” from Go To.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The target cell enters the viewport.

## Invariants

- Scrolling leaves the column order unchanged.

<!-- kit-reference-start -->
## Kit reference for DataTable

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/data_table_story.rs`.

Page title — **DataTable**

Page description — “A complex data table with selection, sorting, column moving, and loading more.”

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevrons-up-down.svg" width="24" height="24" alt="ChevronsUpDown"> | ChevronsUpDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/sort-ascending.svg" width="24" height="24" alt="SortAscending"> | SortAscending | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/sort-descending.svg" width="24" height="24" alt="SortDescending"> | SortDescending | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/20-datatable.jpg](../../../design/explorer-review/reference/light/20-datatable.jpg) | 1141 × 1399 | 192, 224, 256, 288, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704, 736, 768, 800, 832, 864, 896, 928, 960, 992, 1024, 1056, 1088, 1120, 1152, 1184, 1216, 1248, 1280, 1312, 1317 |
| [dark/20-datatable.jpg](../../../design/explorer-review/reference/dark/20-datatable.jpg) | 1141 × 1399 | 224, 256, 288, 305, 337, 369, 401, 433, 465, 497, 529, 561, 593, 625, 657, 689, 721, 753, 785, 817, 849, 881, 913, 945, 977, 1009, 1041, 1073, 1105, 1137, 1169, 1201, 1233, 1265, 1297 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 20-datatable](../../../design/explorer-review/reference/light/20-datatable.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DataTable | 272 | 61 | 105 | 18 |
| A complex data table with selection, sorting, column moving, and loading more. | 272 | 100 | 571 | 15 |
| Export CSV | 1043 | 159 | 73 | 13 |
| Stock | 454 | 204 | 36 | 10 |
| Quote | 1054 | 204 | 38 | 11 |
| Identity | 448 | 236 | 47 | 12 |
| Change | 747 | 236 | 48 | 13 |
| Last | 1060 | 236 | 26 | 10 |
| Market | 341 | 268 | 43 | 10 |
| Name | 401 | 268 | 36 | 10 |
| Symbol | 581 | 268 | 46 | 12 |
| Volume | 909 | 268 | 46 | 10 |
| HK | 341 | 620 | 18 | 10 |
| HK | 341 | 652 | 18 | 10 |
| HK | 341 | 908 | 18 | 10 |
| 0700.HK | 581 | 1036 | 55 | 10 |
| HK | 341 | 1260 | 18 | 10 |
| HK | 341 | 1292 | 18 | 10 |

[Dark · 20-datatable](../../../design/explorer-review/reference/dark/20-datatable.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DataTable | 272 | 61 | 105 | 18 |
| A complex data table with selection, sorting, column moving, and loading more. | 272 | 100 | 571 | 15 |
| Export CSV | 1043 | 158 | 73 | 14 |
| HK | 341 | 349 | 18 | 10 |
| HK | 341 | 797 | 18 | 10 |
| HK | 341 | 1053 | 18 | 10 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `escape` | Cancel | Shared | `component/src/table/data_table.rs#L20` |
| `up` | Select Up | Shared | `component/src/table/data_table.rs#L21` |
| `down` | Select Down | Shared | `component/src/table/data_table.rs#L22` |
| `left` | Select Prev Column | Shared | `component/src/table/data_table.rs#L23` |
| `right` | Select Next Column | Shared | `component/src/table/data_table.rs#L24` |
| `home` | Select First | Shared | `component/src/table/data_table.rs#L25` |
| `end` | Select Last | Shared | `component/src/table/data_table.rs#L26` |
| `pageup` | Select Page Up | Shared | `component/src/table/data_table.rs#L27` |
| `pagedown` | Select Page Down | Shared | `component/src/table/data_table.rs#L28` |

### Finish a lazy batch

The table waits one second before adding 200 stocks. The loading state clears after each batch.
Stop requesting batches when the total reaches 6,000. The separate refresh timer checks for updates every 33 milliseconds.

[See the scenarios for Lazy loading appends the next table batch](#scenario-reference-1).

### Open DataTable from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/20-datatable.jpg)

The desktop sidebar places **DataTable** at position 20, counting Introduction as the first page.
The filter `table` returns DataTable, Table in that order. Initially it opens DataTable.

[See the scenarios for The exact DataTable title opens data table examples](#scenario-reference-2).

### Keep the table position during a theme preview

[Open the theme picker](../../98-welcome/features/03-story.md#preview-and-restore-a-gallery-theme) above a scrolled table.
The [light picker](../../98-welcome/features/images/palette.jpg) and [dark preview](../../98-welcome/features/images/palette-dark.jpg) leave the same rows in place.

![DataTable after restoring Default Light](../../98-welcome/features/images/theme-restored.jpg)

The example has 5,000 rows and 45 columns. Its range reads “Current · rows 226..259 · columns 0..5”.
Row 226 is partly visible below the headers. The first complete row is 227. Row 258 is partly visible at the bottom.
In this capture, row 230 shows US, NetEase Inc. ADR, NTES.US, +9.17, +0.02%, 3.40M and 401.10.
Use the values present before preview in a new session. The generated companies and prices can differ.
The price column stays at the right edge. Keep positive changes green and negative changes red in both themes.

### Live Kit observation on Mac

The toolbar starts at Medium, Default header height, 5000 rows and zero extra columns. Options, Go To and Export CSV follow.
The table exposes sort actions for Symbol, Chg and Chg%.

### Symbols by state

Unsorted columns use [ChevronsUpDown](../../../design/kit-icons/chevrons-up-down.svg). Ascending and descending columns use [SortAscending](../../../design/kit-icons/sort-ascending.svg) and [SortDescending](../../../design/kit-icons/sort-descending.svg).
The standard empty table uses [Inbox](../../../design/kit-icons/inbox.svg).

Kit source under `crates/component/src` — `table/state.rs`, `table/delegate.rs`.

### Read the stock columns across the full width

Kit `data_table_story.rs` gives this initial order. Count from one here. Keep the original header abbreviations.

| Positions | Headers in order |
| --- | --- |
| 1–5 | ID, Market, Name, Symbol, Chg |
| 6–10 | Chg%, Volume, Turnover, Market Cap, TTM |
| 11–15 | 5m Ranking, 60d Ranking, Year Chg%, Bid, Bid Vol |
| 16–20 | Ask, Ask Vol, Open, Prev Close, High |
| 21–25 | Low, Turnover Rate, Rise Rate, Amplitude, P/E |
| 26–30 | P/B, Volume Ratio, Bid Ask Ratio, Latest Pre Close, Latest Post Close |
| 31–35 | Pre Mkt Cap, Pre Mkt%, Pre Mkt Chg, Post Mkt Cap, Post Mkt% |
| 36–40 | Post Mkt Chg, Float Cap, Shares, Float Shares, 5d Ranking |
| 41–45 | 10d Ranking, 30d Ranking, 120d Ranking, 250d Ranking, Price |

The first four widths are 60, 60, 180 and 100 pixels. Keep Price at the right when fixed columns are active.
Extra Columns offers None, 4, 8, 16 and 32. Insert these columns before Price.
Options has three groups, separated by rules.

1. Loop Selection, Column Resize, Column Order, Sortable, Column Selectable, Row Selectable, Cell Selectable, Row Header, Fixed Column.
2. Striped Rows, Loading, Lazy Load, Refresh Data, Group Headers.
3. Clear Selection.

Go To puts Top and Bottom above a divider. Cell 5:3 and Cell 10:7 follow it.
Export CSV opens a path chooser in Downloads with `export.csv` as the suggested file name.
CSV means comma-separated values.

[See the scenarios for Table navigation and cell actions reach off-screen columns](#scenario-reference-3).

Refresh Data considers only the first 2,000 rows every 33 milliseconds. The affected quotes vary with each update.
Descending Symbol uses symbol order. Descending Chg and Chg% both use the raw change. Other directions restore identifier order.


### Distinguish the row menu from the page controls

Kit `data_table_story.rs` offers 48px, Large, Medium, Small and XSmall in the Size menu.
Header Row Height offers Default, 40px and 48px.
Rows offers 100, 500, 5,000, 10,000 and 1,000,000. The trigger shows the row count without grouping commas.

[See the scenarios for A row menu applies to its source row](#scenario-reference-4).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: DataTable in the component gallery

  Rule: Open DataTable. The toolbar has Size, Header Row Height, Rows, Extra Columns, Options, Go To and Export CSV

    Scenario: Open DataTable
      Given I have the component gallery open
      When I open DataTable
      Then the toolbar has Size, Header Row Height, Rows, Extra Columns, Options, Go To and Export CSV
      And the controls form one right-aligned strip above one stock table
      And the footer separates totals from the current ranges without a cell suffix

  Rule: The sixth row shows the selected Symbol and the footer ends with “· cell 5:3”

    Scenario: Choose Cell 5:3
      Given the table contains at least eleven rows and eight columns
      When I choose Cell 5:3
      Then the sixth row shows the selected Symbol and the footer ends with “· cell 5:3”

  Rule: The eleventh row shows the selected Turnover and the footer ends with “· cell 10:7”

    Scenario: Choose Cell 10:7
      Given the first jump is visible
      When I choose Cell 10:7
      Then the eleventh row shows the selected Turnover and the footer ends with “· cell 10:7”
      And the previous cell loses its selection

  Rule: The row, column and cell highlights disappear without changing totals

    Scenario: Choose Clear Selection
      Given a cell is selected
      When I choose Clear Selection
      Then the row, column and cell highlights disappear without changing totals

  Rule: The last record has ID 99 and its values stay under the correct column labels

    Scenario: Choose Bottom
      Given the table has 100 rows
      When I choose Bottom
      Then the last record has ID 99 and its values stay under the correct column labels

  Rule: The first record has ID 0 and the heading remains aligned

    Scenario: Choose Top
      Given the bottom is visible
      When I choose Top
      Then the first record has ID 0 and the heading remains aligned

  Rule: 100, 500, 5,000, 10,000 and 1,000,000 appear and only the current count is checked

    Scenario: Read Rows
      Given the row choices are open
      When I read Rows
      Then 100, 500, 5,000, 10,000 and 1,000,000 appear and only the current count is checked

  Rule: The total reads “Total · 5000 rows · 53 columns” and every existing column retains its values

    Scenario: Choose 8 extra columns
      Given the table has no extra columns
      When I choose 8 extra columns
      Then the total reads “Total · 5000 rows · 53 columns” and every existing column retains its values
      And Column 1 through Column 8 show -- before the fixed Price column

  Rule: SortDescending replaces ChevronsUpDown on Price

    Scenario: Sort descending by price
      Given Price shows ChevronsUpDown and the first three records display 20.00, 3.00 and 100.00 in identifier order
      When I activate the Price sort mark
      Then SortDescending replaces ChevronsUpDown on Price
      And the same three records still display 20.00, 3.00 and 100.00 in identifier order

  Rule: SortAscending replaces SortDescending on Price

    Scenario: Sort ascending by price
      Given Price shows SortDescending and the first three records display 20.00, 3.00 and 100.00 in identifier order
      When I activate the Price sort mark
      Then SortAscending replaces SortDescending on Price
      And the same three records still display 20.00, 3.00 and 100.00 in identifier order

  Rule: The Name heading and cells measure 220 pixels across

    Scenario: Widen Name
      Given Column Resize is on and the Name heading and cells measure 180 pixels across
      When I drag the Name divider 40 pixels to the right
      Then the Name heading and cells measure 220 pixels across
      And the neighboring symbols stay aligned with their original records

  Rule: The Name heading and cells still measure 220 pixels across

    Scenario: Keep Name width with Column Resize off
      Given Column Resize is off and the Name heading and cells measure 220 pixels across
      When I drag the Name divider 40 pixels to the right
      Then the Name heading and cells still measure 220 pixels across
      And the neighboring symbols stay aligned with their original records

  Rule: The symbols move with their heading and each stays paired with its company

    Scenario: Move Symbol before Name
      Given column ordering is enabled
      When I move Symbol before Name
      Then the symbols move with their heading and each stays paired with its company

  Rule: ID, Market, Name and Symbol stay fixed at the left in that order

    Scenario: Scroll right
      Given the initial fixed columns are visible
      When I scroll right
      Then ID, Market, Name and Symbol stay fixed at the left in that order
      And Price stays fixed at the right while the middle columns move

  Rule: Alternating rows change background without changing their values

    Scenario: Enable Striped Rows
      Given the regular rows are visible
      When I enable Striped Rows
      Then alternating rows change background without changing their values

  Rule: One placeholder header and four placeholder rows replace the grid

    Scenario: Turn Loading on
      Given the table has data
      When I turn Loading on
      Then one placeholder header and four placeholder rows replace the grid
      And each has four bars and stale values cannot be selected

  Rule: The two rows span these columns in order

    Scenario: Enable Group Headers
      Given I switch off Group Headers on the initial 45 columns
      When I enable Group Headers
      Then the two rows span these columns in order
        | Row | Heading | Columns |
        | Upper | Stock | 4 |
        | Upper | Market Data | 9 |
        | Upper | Quotes | 8 |
        | Upper | Stats | 7 |
        | Upper | Extended Hours | 8 |
        | Upper | Shares & Rankings | 8 |
        | Upper | Quote | 1 |
        | Lower | Identity | 4 |
        | Lower | Change | 2 |
        | Lower | Turnover | 4 |
        | Lower | Momentum | 3 |
        | Lower | Order Book | 4 |
        | Lower | Session | 4 |
        | Lower | Activity | 3 |
        | Lower | Valuation | 2 |
        | Lower | Ratios | 2 |
        | Lower | Pre & Post Market | 8 |
        | Lower | Shares | 3 |
        | Lower | Rankings | 5 |
        | Lower | Last | 1 |

  Rule: Shares & Rankings spans 16 columns and Rankings spans 13

    Scenario: Extend the final group before Price
      Given both header rows are visible without extra columns
      When I choose 8 extra columns
      Then Shares & Rankings spans 16 columns and Rankings spans 13
      And Quote and Last each span only Price at the right edge

  Rule: The saved rows and headers match the chosen table without a success notice on the page

    Scenario: Export CSV to an available destination
      Given a fixed example shows a Price of 20.50
      When I export CSV to an available destination
      Then the saved rows and headers match the chosen table without a success notice on the page
      And the saved Price reads 20.500 while the table still shows 20.50

  Rule: No completed export appears and the page shows no success message

    Scenario: Export CSV again
      Given the first export succeeds and the destination rejects a second write
      When I export CSV again
      Then no completed export appears and the page shows no success message

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A complex data table with selection, sorting, column moving, and loading more. |

  Rule: Group Headers is checked and these controls appear in order

    Scenario: Read Options for DataTable
      Given the original table is open
      When I read Options for DataTable
      Then Group Headers is checked and these controls appear in order
        | Position | Option |
        | 1 | Loop Selection |
        | 2 | Column Resize |
        | 3 | Column Order |
        | 4 | Sortable |
        | 5 | Column Selectable |
        | 6 | Row Selectable |
        | 7 | Cell Selectable |
        | 8 | Row Header |
        | 9 | Fixed Column |
        | 10 | Striped Rows |
        | 11 | Loading |
        | 12 | Lazy Load |
        | 13 | Refresh Data |
        | 14 | Group Headers |
        | 15 | Clear Selection |

  Rule: The save dialog proposes export.csv and retains the current table selection

    Scenario: Open Export CSV
      Given the table has a selected cell
      When I open Export CSV
      Then the save dialog proposes export.csv and retains the current table selection

  Rule: No new file appears and the same cell stays selected

    Scenario: Cancel the export
      Given the save dialog proposes export.csv
      When I cancel the export
      Then no new file appears and the same cell stays selected

  Rule: Price stays on the right with each value aligned to its original row

    Scenario: Scroll the financial columns horizontally
      Given Fixed Column is checked
      When I scroll the financial columns horizontally
      Then Price stays on the right with each value aligned to its original row

  Rule: Size reads Medium, Header Row Height reads Default, Rows reads 5000 and Extra Columns reads 0

    Scenario: Read the initial controls and footer
      Given the table is untouched
      When I read the initial controls and footer
      Then Size reads Medium, Header Row Height reads Default, Rows reads 5000 and Extra Columns reads 0
      And the total reads “Total · 5000 rows · 45 columns”
      And Symbol, Chg, Chg% and Price show ChevronsUpDown while ID and Volume have no sort marker
      And body rows and column headings each measure 32 pixels

  Rule: XYZ precedes DEF and ABC with each original price still beside its symbol

    Scenario: Choose Descending on Symbol
      Given the first three records have symbols ABC, XYZ and DEF in identifier order
      When I choose Descending on Symbol
      Then XYZ precedes DEF and ABC with each original price still beside its symbol
```

<!-- gallery-cases-end -->

```gherkin
Rule: The target cell enters the viewport

  Scenario: The target cell enters the viewport
    Given The full data set includes the target cell
    When I choose “Cell 5:3” from Go To
    Then The target cell enters the viewport
    And Symbol on the sixth row has the selection mark
    And the footer ends with “· cell 5:3”
```

```gherkin
Rule: The cell selection mark disappears

  Scenario: The cell selection mark disappears
    Given The Options menu is open and a cell is selected
    When I choose Clear Selection
    Then The cell selection mark disappears
    And the footer loses its cell suffix and retains both totals
```

<a id="scenario-reference-1"></a>

### Kit reference – Lazy loading appends the next table batch

```gherkin
Rule: Lazy loading appends the next table batch
Scenario: Finish a lazy batch
  Given lazy loading is active and the table has 5,800 stocks
  When I scroll to the loading boundary
  Then loading ends with 6,000 stocks
  And scrolling to the end again adds no stocks
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact DataTable title opens data table examples

```gherkin
Rule: The exact DataTable title opens data table examples
Scenario: Choose DataTable among matching titles
  Given the sidebar search contains "table"
  When I choose the row named "DataTable"
  Then the highlighted row, heading and status name all read "DataTable"
  And the sidebar search still contains "table"
  And the body shows the DataTable example
```

<a id="scenario-reference-3"></a>

### Kit reference – Table navigation and cell actions reach off-screen columns

```gherkin
Rule: Table navigation and cell actions reach off-screen columns
Scenario: Go to a cell outside the current view
  Given the columns retain their initial order and the last row is visible
  When I choose Cell 5:3
  Then the sixth row comes into view
  And the selected cell is in Symbol

Scenario: Keep Price after the extra columns
  Given the original 45 columns appear with fixed columns active
  When I choose 4 under Extra Columns
  Then four additional columns follow 250d Ranking
  And Price remains the last of 49 columns

Scenario: Read the second cell shortcut
  Given the columns retain their initial order
  When I choose Cell 10:7
  Then row eleven comes into view with Turnover selected
```

<a id="scenario-reference-4"></a>

### Kit reference – A row menu applies to its source row

```gherkin
Rule: A row menu applies to its source row
Scenario: Read the first row menu
  Given the first data row is visible
  When I open its secondary menu
  Then Selected Row: 0 appears above a divider
  And the remaining commands read Size 48px, Size Large, Size Medium, Size Small and Size XSmall
```

## Gallery acceptance checks

- **Toolbar settings**. Compare the sizes and record dimensions with the toolbar labels below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
- **Table options**. Exercise each selection, column and data option below independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Go To and export**. Verify the four scroll targets and compare the export contents with the current rows. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654)
- **Control size**. Choose 48px and check that body rows measure 48 pixels. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1464)
- **Header height**. Start with 48-pixel rows. Choose 40px for the header. Check that only the header changes to 40 pixels. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1494-L1517)
- **Row count**. Change the row count and check the resulting data length. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1518-L1543)
- **Extra columns**. Add extra columns and check the resulting header count. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1544-L1576)
- **Loop selection**. Move past the last selectable row with looping enabled. Verify selection wraps. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column resize**. Drag a column divider and check the corresponding width. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column order**. Move one header and check that its column cells follow it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Sorting**. Sort Symbol descending. Price changes its marker without reordering records. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Column selection**. Select a column and check its header and selection indication. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Row selection**. Select a row and check its selection indication. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Cell selection**. Enable Cell Selectable. Select a cell and check the indication at its row and column intersection. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Row headers**. Enable Cell Selectable. Check that Row Header adds a narrow blank strip. Disable Row Header and check its removal. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Fixed columns**. Scroll horizontally and verify the fixed columns stay visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Striped rows**. Enable stripes and compare adjacent row fills. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Loading**. Enable Loading and check the loading display. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Lazy load**. Scroll to the end with Lazy Load enabled and check that 200 rows appear after one second. At 6000 rows, [scroll again](../checks/04-acceptance/visuals.md#verify-the-last-incremental-load). Keep one “· complete” suffix and the same total. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Refresh data**. Enable Refresh Data and observe the resulting data update. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Group headers**. Enable group headers and check that the headings identify their groups. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Clear selection**. Clear Selection and check that the previous selection mark disappears. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1577-L1651)
- **Go to top**. Choose Top and check that the first row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to bottom**. Choose Bottom and check that the last row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to cell 5,3**. Choose Cell 5:3 and check the target is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Go to cell 10,7**. Choose Cell 10:7 and check the target is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1654-L1659)
- **Export CSV**. Choose Export CSV and compare the header and record values in the saved comma-separated values file. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1662)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Sortable headers | ChevronsUpDown marks an unsorted sortable column. SortAscending and SortDescending identify the active direction. Keep row selection separate. |
| Toolbar | One joined strip has six menus followed by Export CSV. |
| Grid | Two group rows precede the headings. The four left columns and Price stay fixed. |
| Footer | The left side shows totals. The right side shows ranges, selection and load state. |

### Light · Stock table, column headers, rows and totals footer

[![Light · Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/light/20-datatable.jpg)](../../../design/explorer-review/reference/light/20-datatable.jpg)

### Dark · Stock table, column headers, rows and totals footer

[![Dark · Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/dark/20-datatable.jpg)](../../../design/explorer-review/reference/dark/20-datatable.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
