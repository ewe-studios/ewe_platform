Feature: GridLayout in the component gallery

  Scenario: Open GridLayout
    Given I have the component gallery open
    When I open GridLayout
    Then Revenue shows $48,210 and Up 12% from last week
    And Orders shows 1,284 with 312 awaiting shipment and Visitors shows 23,906 with Peak at 14:00
    And Conversion shows 5.4% against 6%, Refunds shows 18 with two needing review and Inventory shows 92% with three products low
    And Notes is pinned
    And the report reads “Rearrange a tile to see the saved layout.”

  Scenario: Drag Orders to an empty position
    Given the dashboard is editable
    When I drag Orders to an empty position
    Then Orders moves once and its saved coordinates reflect its new position

  Scenario: Resize Revenue
    Given Revenue is selected
    When I resize Revenue
    Then its dimensions change in the layout report without changing $48,210

  Scenario: Try to drag Notes
    Given Notes is pinned
    When I try to drag Notes
    Then Notes keeps its position and the neighboring tiles still fit around it

  Scenario: Drop a tile onto an occupied space
    Given Prevent collision is enabled
    When I drop a tile onto an occupied space
    Then the two tiles do not overlap

  Scenario: Enable One column
    Given the layout has several columns
    When I enable One column
    Then the dashboard forms one vertical sequence without losing any tile

  Scenario: Try to resize Inventory
    Given Editable is off
    When I try to resize Inventory
    Then the dimensions stay fixed

  Scenario: Choose Reset layout
    Given the dashboard has changed
    When I choose Reset layout
    Then the original seven tiles regain their positions and sizes

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A grid whose items can be dragged and resized into place. |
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
    Given Revenue occupies three columns and two rows
    When I shrink Revenue beyond its minimum
    Then Revenue keeps three columns and two rows

  Scenario: Enlarge Conversion beyond its maximum
    Given Conversion is eight columns wide and four rows high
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
    Given Orders has keyboard focus at column 6 and row 0 in Free mode
    And Orders spans three columns and two rows with one empty column to its right
    When I press Right Arrow on Orders
    Then Orders advances one column without a size change
    And the saved layout includes “orders (7, 0) 3×2”

  Scenario: Press Shift and Right Arrow on Orders
    Given Orders is three columns wide with room to grow
    When I press Shift and Right Arrow on Orders
    Then Orders becomes four columns wide without changing its left edge

  Scenario: Drag a tile by its body
    Given the separate Drag Handle example has four tiles
    When I drag a tile by its body
    Then none of the four tiles move

  Scenario: Drag a header into an empty position
    Given the separate Drag Handle example has four tiles
    When I drag a header into an empty position
    Then only the lower grid changes and the dashboard keeps all seven positions

  Scenario: Select Orders before moving any tile
    Given the dashboard has its original layout and no selection
    When I click Orders
    Then the report reads “Selected: orders”
