Feature: VirtualList in the component gallery

  Scenario: Open VirtualList
    Given I have the component gallery open
    When I open VirtualList
    Then the opening reply reads "Visible: 0..0" before layout
    And the next render at 1141 by 1399 reads "Visible: 0..34" before any interaction
    And Dataset shows Standard and Axis shows Both
    And Top, Row 50, Center 25 and Bottom follow in order
    And the first row reads row: 0 followed by 1, 2, 3 and successive column numbers
    And each later row increments its row number and repeats the column sequence

  Scenario: Choose Row 50
    Given Standard is open at Bottom
    When I choose Row 50
    Then row 50 aligns with the top and row 51 follows
    And the displayed visible range includes row 50

  Scenario: Choose Center 25
    Given row 50 is at the top
    When I choose Center 25
    Then row 25 moves to the middle with 24 above and 26 below

  Scenario: Choose Bottom
    Given the middle of Standard is visible
    When I choose Bottom
    Then the last visible row is 4999

  Scenario: Choose Top
    Given the last row is visible
    When I choose Top
    Then row 0 returns to the top and the visible range starts at zero

  Scenario: Scroll to the far lower right
    Given Wide is selected with Both axes
    When I scroll to the far lower right
    Then the last row is 99 and the final column reads 99

  Scenario: Choose Bottom in Stress
    Given Stress is selected
    When I choose Bottom in Stress
    Then the last row is 499999 and adjacent row numbers remain consecutive

  Scenario: Read the whole grid
    Given Short is selected
    When I read the whole grid
    Then rows 0 through 4 each show columns 1 through 9 and no extra row
    And horizontal scrolling reveals the last columns without moving the rows vertically

  Scenario: Choose Vertical
    Given Both is selected
    When I choose Vertical
    Then only the vertical scrollbar is available on Standard

  Scenario: Choose Horizontal
    Given Both is selected with Wide data
    When I choose Horizontal
    Then only the horizontal scrollbar is available

  Scenario: Choose Both
    Given Horizontal is selected
    When I choose Both
    Then both scrollbars return for Wide data

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Add vertical or horizontal, or both scrollbars to a container, and use `virtual_list` to render a large number of items. |

  Scenario: Scroll across the first row
    Given the Standard dataset has just opened
    When I scroll across the first row
    Then row: 0 precedes columns 1 through 99

  Scenario: Return to Standard
    Given Wide is selected
    When I return to Standard
    Then the 5000 rows return with the row label and columns 1 through 29

  Scenario: Scroll across the last row
    Given Stress is selected
    When I scroll across the last row
    Then row: 499999 precedes columns 1 through 99

  Scenario: Measure the data cells
    Given the initial Standard grid is visible
    When I compare the first row label with its adjacent numbered cells
    Then each cell is 100 pixels wide and 30 pixels high

  Scenario: Read the range after scrolling
    Given the visible range has updated after a scroll
    When I compare Visible with the reported row interval
    Then Visible uses two periods between the first included index and the first excluded index
    And Bottom in Standard reports Visible: 4967..5000 at the reference size
    And a reported range of 50..60 includes row 50 through row 59 and excludes row 60
