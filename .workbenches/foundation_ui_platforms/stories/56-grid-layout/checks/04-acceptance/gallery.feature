Feature: GridLayout in the component gallery

  Scenario: Open GridLayout
    Given I have the component gallery open
    When I open GridLayout
    Then Dashboard supplies these exact card texts
      | Title | Value | Detail |
      | Revenue | $48,210 | Up 12% from last week |
      | Orders | 1,284 | 312 awaiting shipment |
      | Visitors | 23,906 | Peak at 14:00 |
      | Conversion | 5.4% | Target 6% |
      | Refunds | 18 | Two need review |
      | Inventory | 92% | Three products low |
      | Notes | Pinned | Locked in place: other tiles flow around it |
    And Drag Handle repeats only the first four cards
    And all cards except Notes have a lower right resize mark
    And the report reads “Rearrange a tile to see the saved layout.”

  Scenario: Drag Orders to an empty position
    Given Dashboard is editable in Free mode
    When I drag Orders seven rows down
    Then only Orders changes and the report includes “orders (6, 7) 3×2”

  Scenario: Resize Revenue
    Given Revenue is selected
    When I drag its corner one column left
    Then the report includes “revenue (0, 0) 5×4” and Revenue keeps $48,210

  Scenario: Try to drag Notes
    Given Notes is pinned
    When I drag Notes three rows down in Free mode
    Then Notes keeps its position and the neighboring tiles still fit around it
    And Notes still shows “Pinned” and “Locked in place: other tiles flow around it” without a resize mark
    And the report reads “Selected: notes”

  Scenario: Drop a tile onto an occupied space
    Given Prevent collision is enabled
    When I drag Orders three columns right onto Visitors in Free mode
    Then all seven positions stay fixed and the report reads “Selected: orders”

  Scenario: Enable One column
    Given the layout has several columns
    When I enable One column
    Then the seven tiles fill one column in reading order without grips
    And dragging Orders leaves the sequence unchanged
    And switching One column off restores all seven original areas

  Scenario: Try to resize Inventory
    Given Editable is off in Free mode
    And dragging Orders seven rows down leaves all seven areas unchanged
    When I try to shrink Inventory by one column and one row
    Then all seven areas stay fixed and the lower grid keeps its grips

  Scenario: Choose Reset layout
    Given I shrink Revenue one column and move Orders seven rows down in Free mode
    When I choose Reset layout
    Then the original seven tiles regain their positions and sizes
    And Free stays active and the report reads “Selected: orders”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | GridLayout | A grid whose items can be dragged and resized into place. |
      | Dashboard | Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it. |
      | Drag Handle | Tiles move only by their header, leaving the body free for its own pointer interaction. |

  Scenario: Read layout positions from zero
    Given the dashboard has just opened
    When I read layout positions from zero
    Then Vertical and Editable are active while Prevent collision and One column are clear
    And the seven tile bounds in grid units are
      | Tile | Column | Row | Width | Height |
      | Revenue | 0 | 0 | 6 | 4 |
      | Orders | 6 | 0 | 3 | 2 |
      | Visitors | 9 | 0 | 3 | 2 |
      | Conversion | 6 | 2 | 6 | 2 |
      | Refunds | 0 | 4 | 4 | 3 |
      | Inventory | 4 | 4 | 4 | 3 |
      | Notes | 8 | 4 | 4 | 3 |

  Scenario: Shrink Revenue beyond its minimum
    Given I shrink Revenue to three columns and two rows in Free mode
    When I shrink Revenue beyond its minimum
    Then Revenue keeps three columns and two rows

  Scenario: Enlarge Conversion beyond its maximum
    Given I move Conversion to column 0 and row 7 in Free mode
    And I resize it to eight columns and four rows
    When I enlarge Conversion beyond its maximum
    Then Conversion keeps eight columns and four rows

  Scenario: Select Free
    Given the modes are visible
    When I select Free
    Then Free replaces Vertical and the original tile values remain

  Scenario: Select Horizontal
    Given Free is selected
    When I select Horizontal
    Then only Horizontal is active and no tile value changes

  Scenario: Press Right Arrow on Orders
    Given I shrink Visitors one column and move it right one column in Free mode
    And I click Orders at column 6 and row 0
    And Orders spans three columns and two rows with one empty column to its right
    When I press Right Arrow on Orders
    Then Orders advances one column without a size change
    And the saved layout includes “orders (7, 0) 3×2”

  Scenario: Press Shift and Right Arrow on Orders
    Given I shrink Visitors one column and move it right one column in Free mode
    And I click Orders at column 6 and row 0
    When I press Shift and Right Arrow on Orders
    Then Orders becomes four columns wide without changing its left edge

  Scenario: Drag a tile by its body
    Given the separate Drag Handle example has four tiles
    When I drag the Orders body five rows down
    Then none of the four tiles move

  Scenario: Drag a header into an empty position
    Given the separate Drag Handle example has four tiles
    When I drag the Orders header five rows down
    Then only lower Orders moves to column 3 and row 5 with size 3×3
    And Dashboard keeps all seven positions and its initial report

  Scenario: Select Orders before moving any tile
    Given the dashboard has its original layout and no selection
    When I click Orders
    Then the report reads “Selected: orders”
