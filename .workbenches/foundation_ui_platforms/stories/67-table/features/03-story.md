# Table — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L141). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L64).

## Verbs (actions)

- Compare INV001 in both sections.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Both show Credit Card and $250.00. Only Bordered labels the Method column.

## Invariants

- Each invoice value remains in its original column.

<!-- kit-reference-start -->
## Kit reference for Table

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/table_story.rs`.

Page title — **Table**

Page description — “A basic table component for directly rendering tabular data.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Bordered | — |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/74-table.jpg](../../../design/explorer-review/reference/light/74-table.jpg) | 1141 × 1399 | 232, 280, 312, 344, 376, 431, 463, 495, 527, 606, 687, 704, 736, 768, 800, 832, 919, 951, 968 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 74-table](../../../design/explorer-review/reference/light/74-table.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Table | 271 | 61 | 57 | 18 |
| A basic table component for directly rendering tabular data. | 272 | 100 | 429 | 15 |
| Default | 272 | 204 | 51 | 12 |
| Invoice | 297 | 260 | 44 | 10 |
| Status | 397 | 260 | 40 | 10 |
| Amount | 867 | 260 | 49 | 10 |
| Date | 1070 | 260 | 29 | 10 |
| Credit Card | 577 | 291 | 72 | 11 |
| PayPal | 577 | 324 | 41 | 13 |
| Bank Transfer | 577 | 355 | 88 | 11 |
| Credit Card | 577 | 387 | 72 | 11 |
| Master Card / Visa | 577 | 410 | 117 | 14 |
| PayPal | 577 | 443 | 41 | 13 |
| Bank Transfer | 577 | 474 | 88 | 11 |
| Credit Card | 577 | 506 | 72 | 11 |
| Total | 297 | 539 | 29 | 10 |
| A list of your recent invoices. | 602 | 562 | 185 | 28 |
| Bordered | 272 | 659 | 65 | 12 |
| Invoice | 298 | 716 | 44 | 10 |
| Method | 398 | 716 | 48 | 10 |
| Amount | 810 | 716 | 49 | 10 |
| Date | 1069 | 716 | 29 | 10 |
| Credit Card | 398 | 747 | 72 | 11 |
| PayPal | 398 | 780 | 41 | 13 |
| Bank Transfer | 398 | 811 | 88 | 11 |
| Credit Card | 398 | 843 | 72 | 11 |
| Master Card / Visa | 398 | 866 | 117 | 14 |
| PayPal | 398 | 899 | 41 | 13 |
| Bank Transfer | 398 | 930 | 88 | 11 |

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

### Keep a multiline payment method in one invoice

The first three amounts are $250.00, $150.00 and $350.00. The fourth payment method uses a second line for the card brands.

[See the scenarios for An invoice can contain a multiline payment method](#scenario-reference-1).

### Open Table from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/74-table.jpg)

The desktop sidebar places **Table** at position 74, counting Introduction as the first page.
The filter `table` returns DataTable, Table in that order. Initially it opens DataTable.

[See the scenarios for The exact Table title opens the invoice tables](#scenario-reference-2).

### Live Kit observation on Mac

Searching Table first selects DataTable. Choose the second result, Table. Size: Medium precedes the tables.
The first table exposes seven data rows with five cells each. A two-cell summary follows.
The next table starts with four cells per data row. Keep the tables separate.


### Read the two invoice tables together

Kit `table_story.rs` gives these values in display order. The fourth method uses two lines in one cell.

| Invoice | Status | Method | Amount | Date |
| --- | --- | --- | ---: | ---: |
| INV001 | Paid | Credit Card | $250.00 | 2024-01-15 |
| INV002 | Pending | PayPal | $150.00 | 2024-02-01 |
| INV003 | Unpaid | Bank Transfer | $350.00 | 2024-02-15 |
| INV004 | Paid | Credit Card<br>Master Card / Visa | $450.00 | 2024-03-01 |
| INV005 | Paid | PayPal | $550.00 | 2024-03-15 |
| INV006 | Pending | Bank Transfer | $200.00 | 2024-04-01 |
| INV007 | Unpaid | Credit Card | $300.00 | 2024-04-15 |

Default gives Invoice 150 pixels. Status spans the status and method cells.
Use extra-small outlined tags with success, warning and danger colors for Paid, Pending and Unpaid respectively.
Align Amount and Date to the right in both tables. Each row takes the hover color under the pointer.

[See the scenarios for Each invoice table summarizes its own rows](#scenario-reference-3).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Table in the component gallery

  Rule: Default and Bordered appear in that order below the Medium size control

    Scenario: Open Table
      Given I have the component gallery open
      When I open Table
      Then Default and Bordered appear in that order below the Medium size control
      And neither table has sort icons, a style switch or a reset button
      And Default shows Invoice, Status, Amount and Date with Status spanning the status and payment method
      And the rows appear in this exact order
        | Invoice | Status | Method | Amount | Date |
        | INV001 | Paid | Credit Card | $250.00 | 2024-01-15 |
        | INV002 | Pending | PayPal | $150.00 | 2024-02-01 |
        | INV003 | Unpaid | Bank Transfer | $350.00 | 2024-02-15 |
        | INV004 | Paid | Credit Card\nMaster Card / Visa | $450.00 | 2024-03-01 |
        | INV005 | Paid | PayPal | $550.00 | 2024-03-15 |
        | INV006 | Pending | Bank Transfer | $200.00 | 2024-04-01 |
        | INV007 | Unpaid | Credit Card | $300.00 | 2024-04-15 |

  Rule: Paid uses a green outline, Pending uses amber and Unpaid uses red

    Scenario: Read the status and payment columns
      Given the seven invoices are visible
      When I read the status and payment columns
      Then Paid uses a green outline, Pending uses amber and Unpaid uses red
      And INV004 shows Credit Card above Master Card / Visa without shifting the amount or date

  Rule: Total spans the first three columns and $2,250.00 closes the row

    Scenario: Read the total
      Given Default shows seven amounts
      When I read the total
      Then Total spans the first three columns and $2,250.00 closes the row
      And the footer has no separate date value
      And the caption reads “A list of your recent invoices.”

  Rule: The bordered table shows Invoice, Method, Amount and Date only

    Scenario: Read Bordered
      Given Default is visible
      When I read Bordered
      Then the bordered table shows Invoice, Method, Amount and Date only
      And its six rows match INV001 through INV006 above in order, including the two payment lines
      And it has no seventh invoice, status tag, total or caption

  Rule: Change the size from start to the selected size. The size control shows the selected size

    Scenario Outline: Change the size from <start> to <choice>
      Given both tables show their original invoices at <start>
      And only <start> has a check mark in the size menu
      When I choose <choice>
      Then the control reads "Size: <choice>"
      And only <choice> has a check mark in the size menu
      And the rows in both tables become <height>
      And both tables retain every invoice, row order, heading, amount and date
      And Default retains its total and caption

      Examples:
        | start  | choice | height  |
        | Medium | XSmall | shorter |
        | XSmall | Small  | taller  |
        | Small  | Medium | taller  |
        | Medium | Large  | taller  |
        | Large  | Medium | shorter |

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A basic table component for directly rendering tabular data. |

  Rule: Only INV002, INV004 and INV006 have #fafafa stripe backgrounds in Default Light

    Scenario: Read alternate row fills
      Given the bordered table is visible
      When I read alternate row fills
      Then only INV002, INV004 and INV006 have #fafafa stripe backgrounds in Default Light

  Rule: Only Default INV004 changes to opaque #f5f5f5 in Default Light

    Scenario: Hover over INV004 in Default
      Given the pointer is outside both tables
      When I hover over INV004 in Default
      Then only Default INV004 changes to opaque #f5f5f5 in Default Light

  Rule: Default recovers its white background and only Bordered INV002 changes to #f5f5f5 in Default Light

    Scenario: Move the pointer to INV002 in Bordered
      Given INV004 is highlighted in Default
      When I move the pointer to INV002 in Bordered
      Then Default recovers its white background and only Bordered INV002 changes to #f5f5f5 in Default Light

  Rule: The requested Invoice widths are 150 pixels in Default and 100 pixels in Bordered

    Scenario: Compare the column geometry
      Given both tables have room for all columns
      When I compare the table headers and total
      Then the requested Invoice widths are 150 pixels in Default and 100 pixels in Bordered
      And Amount and Date align to the right in both tables
      And the Default total amount spans the Amount and Date columns

  Rule: The table rows grow while Paid, Pending and Unpaid keep their extra-small tags

    Scenario: Inspect the fixed status size
      Given the page size is Medium
      When I choose Large
      Then the table rows grow while Paid, Pending and Unpaid keep their extra-small tags
```

<!-- gallery-cases-end -->

```gherkin
Rule: Both show Credit Card and $250.00. Only Bordered labels the Method column

  Scenario: Both show Credit Card and $250.00. Only Bordered labels the Method column
    Given Default shows seven invoices and Bordered repeats the first six
    When I compare INV001 in both sections
    Then Both show Credit Card and $250.00. Only Bordered labels the Method column
```

```gherkin
Rule: The footer displays $2,250.00 at the right edge

  Scenario: The footer displays $2,250.00 at the right edge
    Given The Default section lists seven invoices
    When I inspect the footer
    Then The footer displays $2,250.00 at the right edge
```

<a id="scenario-reference-1"></a>

### Kit reference – An invoice can contain a multiline payment method

```gherkin
Rule: An invoice can contain a multiline payment method
Scenario: Keep a multiline payment method in one invoice
  Given I locate INV004
  When I read across that invoice
  Then Credit Card appears above Master Card / Visa in the same cell
  And the amount is $450.00 and the date is 2024-03-01
  And INV005 starts below both method lines
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Table title opens the invoice tables

```gherkin
Rule: The exact Table title opens the invoice tables
Scenario: Choose Table among matching titles
  Given the sidebar search contains "table"
  When I choose the row named "Table"
  Then the highlighted row, heading and status name all read "Table"
  And the sidebar search still contains "table"
  And the body shows the Table example
```

<a id="scenario-reference-3"></a>

### Kit reference – Each invoice table summarizes its own rows

```gherkin
Rule: Each invoice table summarizes its own rows
Scenario: Read the complete invoice summary
  Given Default shows all seven invoices
  When I read below INV007
  Then Total spans the first three columns
  And $2,250.00 aligns right across the last two columns
  And the caption reads “A list of your recent invoices.”

Scenario: Read the shorter set
  Given the Default table ends with its caption
  When I continue to Bordered
  Then the rounded one-pixel frame contains INV001 through INV006
  And the headers read Invoice, Method, Amount and Date
  And Invoice occupies 100 pixels
  And rows two, four and six have the alternate background
  And the table ends after INV006 without a summary or caption
```

## Gallery acceptance checks

- **Default**. Check the Status span, seven invoice rows and right edge total. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L98-L134)
- **Bordered**. Check six rows, alternate shading and the Method column with no Status column. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L137-L171)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Bordered | Paid, Pending and Unpaid are outlined text tags in green, amber and red. Bordered omits the status tags. Neither example shows sort symbols. |

### Light · Default, Bordered

[![Light · Default, Bordered](../../../design/explorer-review/reference/light/74-table.jpg)](../../../design/explorer-review/reference/light/74-table.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [section measurements and visual checks](../checks/04-acceptance/visuals.md) with all fifteen gallery examples.
Run each scenario locally and through the in-process server.
