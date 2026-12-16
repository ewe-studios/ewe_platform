Feature: DataTable in the component gallery

  Scenario: Open DataTable
    Given I have the component gallery open
    When I open DataTable
    Then the toolbar has Size, Header Row Height, Rows, Extra Columns, Options, Go To and Export CSV
    And the controls form one right-aligned strip above one stock table
    And the footer separates totals from the current ranges without a cell suffix

  Scenario: Choose Cell 5:3
    Given the table contains at least eleven rows and eight columns
    When I choose Cell 5:3
    Then the sixth row shows the selected Symbol and the footer ends with “· cell 5:3”

  Scenario: Choose Cell 10:7
    Given the first jump is visible
    When I choose Cell 10:7
    Then the eleventh row shows the selected Turnover and the footer ends with “· cell 10:7”
    And the previous cell loses its selection

  Scenario: Choose Clear Selection
    Given a cell is selected
    When I choose Clear Selection
    Then the row, column and cell highlights disappear without changing totals

  Scenario: Choose Bottom
    Given the table has 100 rows
    When I choose Bottom
    Then the last record has ID 99 and its values stay under the correct column labels

  Scenario: Choose Top
    Given the bottom is visible
    When I choose Top
    Then the first record has ID 0 and the heading remains aligned

  Scenario: Read Rows
    Given the row choices are open
    When I read Rows
    Then 100, 500, 5,000, 10,000 and 1,000,000 appear and only the current count is checked

  Scenario: Choose 8 extra columns
    Given the table has no extra columns
    When I choose 8 extra columns
    Then the total reads “Total · 5000 rows · 53 columns” and every existing column retains its values
    And Column 1 through Column 8 show -- before the fixed Price column

  Scenario: Sort descending by price
    Given Price shows ChevronsUpDown and the first three records display 20.00, 3.00 and 100.00 in identifier order
    When I activate the Price sort mark
    Then SortDescending replaces ChevronsUpDown on Price
    And the same three records still display 20.00, 3.00 and 100.00 in identifier order

  Scenario: Sort ascending by price
    Given Price shows SortDescending and the first three records display 20.00, 3.00 and 100.00 in identifier order
    When I activate the Price sort mark
    Then SortAscending replaces SortDescending on Price
    And the same three records still display 20.00, 3.00 and 100.00 in identifier order

  Scenario: Widen Name
    Given Column Resize is on and the Name heading and cells measure 180 pixels across
    When I drag the Name divider 40 pixels to the right
    Then the Name heading and cells measure 220 pixels across
    And the neighboring symbols stay aligned with their original records

  Scenario: Keep Name width with Column Resize off
    Given Column Resize is off and the Name heading and cells measure 220 pixels across
    When I drag the Name divider 40 pixels to the right
    Then the Name heading and cells still measure 220 pixels across
    And the neighboring symbols stay aligned with their original records

  Scenario: Move Symbol before Name
    Given column ordering is enabled
    When I move Symbol before Name
    Then the symbols move with their heading and each stays paired with its company

  Scenario: Scroll right
    Given the initial fixed columns are visible
    When I scroll right
    Then ID, Market, Name and Symbol stay fixed at the left in that order
    And Price stays fixed at the right while the middle columns move

  Scenario: Enable Striped Rows
    Given the regular rows are visible
    When I enable Striped Rows
    Then alternating rows change background without changing their values

  Scenario: Turn Loading on
    Given the table has data
    When I turn Loading on
    Then one placeholder header and four placeholder rows replace the grid
    And each has four bars and stale values cannot be selected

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

  Scenario: Extend the final group before Price
    Given both header rows are visible without extra columns
    When I choose 8 extra columns
    Then Shares & Rankings spans 16 columns and Rankings spans 13
    And Quote and Last each span only Price at the right edge

  Scenario: Export CSV to an available destination
    Given a fixed example shows a Price of 20.50
    When I export CSV to an available destination
    Then the saved rows and headers match the chosen table without a success notice on the page
    And the saved Price reads 20.500 while the table still shows 20.50

  Scenario: Export CSV again
    Given the first export succeeds and the destination rejects a second write
    When I export CSV again
    Then no completed export appears and the page shows no success message

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A complex data table with selection, sorting, column moving, and loading more. |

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

  Scenario: Open Export CSV
    Given the table has a selected cell
    When I open Export CSV
    Then the save dialog proposes export.csv and retains the current table selection

  Scenario: Cancel the export
    Given the save dialog proposes export.csv
    When I cancel the export
    Then no new file appears and the same cell stays selected

  Scenario: Scroll the financial columns horizontally
    Given Fixed Column is checked
    When I scroll the financial columns horizontally
    Then Price stays on the right with each value aligned to its original row

  Scenario: Read the initial controls and footer
    Given the table is untouched
    When I read the initial controls and footer
    Then Size reads Medium, Header Row Height reads Default, Rows reads 5000 and Extra Columns reads 0
    And the total reads “Total · 5000 rows · 45 columns”
    And Symbol, Chg, Chg% and Price show ChevronsUpDown while ID and Volume have no sort marker
    And body rows and column headings each measure 32 pixels

  Scenario: Choose Descending on Symbol
    Given the first three records have symbols ABC, XYZ and DEF in identifier order
    When I choose Descending on Symbol
    Then XYZ precedes DEF and ABC with each original price still beside its symbol
