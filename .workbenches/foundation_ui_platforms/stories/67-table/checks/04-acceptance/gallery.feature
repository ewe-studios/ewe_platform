Feature: Table in the component gallery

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

  Scenario: Read the status and payment columns
    Given the seven invoices are visible
    When I read the status and payment columns
    Then Paid uses a green outline, Pending uses amber and Unpaid uses red
    And INV004 shows Credit Card above Master Card / Visa without shifting the amount or date

  Scenario: Read the total
    Given Default shows seven amounts
    When I read the total
    Then Total spans the first three columns and $2,250.00 closes the row
    And the footer has no separate date value
    And the caption reads “A list of your recent invoices.”

  Scenario: Read Bordered
    Given Default is visible
    When I read Bordered
    Then the bordered table shows Invoice, Method, Amount and Date only
    And its six rows match INV001 through INV006 above in order, including the two payment lines
    And it has no seventh invoice, status tag, total or caption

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

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A basic table component for directly rendering tabular data. |

  Scenario: Read alternate row fills
    Given the bordered table is visible
    When I read alternate row fills
    Then only INV002, INV004 and INV006 have #fafafa stripe backgrounds in Default Light

  Scenario: Hover over INV004 in Default
    Given the pointer is outside both tables
    When I hover over INV004 in Default
    Then only Default INV004 changes to opaque #f5f5f5 in Default Light

  Scenario: Move the pointer to INV002 in Bordered
    Given INV004 is highlighted in Default
    When I move the pointer to INV002 in Bordered
    Then Default recovers its white background and only Bordered INV002 changes to #f5f5f5 in Default Light

  Scenario: Compare the column geometry
    Given both tables have room for all columns
    When I compare the table headers and total
    Then the requested Invoice widths are 150 pixels in Default and 100 pixels in Bordered
    And Amount and Date align to the right in both tables
    And the Default total amount spans the Amount and Date columns

  Scenario: Inspect the fixed status size
    Given the page size is Medium
    When I choose Large
    Then the table rows grow while Paid, Pending and Unpaid keep their extra-small tags
