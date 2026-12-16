# Table — Story

<!-- kit-reference-start -->
## Kit reference for Table

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Scenario: Keep a multiline payment method in one invoice
  Given I locate INV004
  When I read across that invoice
  Then Credit Card appears above Master Card / Visa in the same cell
  And the amount is $450.00 and the date is 2024-03-01
  And INV005 starts below both method lines
```

### Open Table from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/74-table.jpg)

The desktop sidebar places **Table** at position 74, counting Introduction as the first page.
The filter `table` returns DataTable, Table in that order. Initially it opens DataTable.

```gherkin
Scenario: Choose Table among matching titles
  Given the sidebar search contains "table"
  When I choose the row named "Table"
  Then the highlighted row, heading and status name all read "Table"
  And the sidebar search still contains "table"
  And the body shows the Table example
```

### Live Kit observation on Mac

Searching Table first selects DataTable. Choose the second result, Table. Size: Medium precedes the tables.
The first table exposes seven data rows with five cells each. A two-cell summary follows.
The next table starts with four cells per data row. Keep the tables separate.

<!-- kit-reference-end -->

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

## Scenarios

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

## Gallery acceptance checks

- **Default**. Check the Status span, seven invoice rows and right edge total. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L98-L134)
- **Bordered**. Check six rows, alternate shading and the Method column with no Status column. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L137-L171)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
