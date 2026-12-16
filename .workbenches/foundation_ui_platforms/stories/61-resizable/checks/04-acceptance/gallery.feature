Feature: Resizable in the component gallery

  Scenario: Open Resizable
    Given I have the component gallery open
    When I open Resizable
    Then Nested Panels shows Left, Center and Right above a second Center and Bottom
    And Growing Panel, Flex Behavior and Programmatic Resize follow

  Scenario: Drag its edge past the minimum
    Given the nested left panel is visible
    When I drag its edge past the minimum
    Then the left width stops at 120 pixels

  Scenario: Drag beyond its maximum
    Given the left panel has room to grow
    When I drag beyond its maximum
    Then its width stops at 300 pixels

  Scenario: Drag its divider toward the bottom
    Given I have enlarged Bottom to 180 pixels
    When I drag its divider toward the bottom
    Then the bottom height stops at 80 pixels

  Scenario: Drag the bottom divider past the displayed 150 pixel limit
    Given Bottom is visible
    When I drag the bottom divider past the displayed 150 pixel limit
    Then moving the divider up 100 pixels increases Bottom from 80 to 180 pixels despite the printed range

  Scenario: Widen Left 2
    Given Growing Panel is visible
    When I widen Left 2 from 200 to 270 pixels
    Then Right (Grow) loses 70 pixels without overlapping the divider

  Scenario: Choose Hide Left
    Given Use flex_none: ON is visible and Right starts at 280 pixels
    When I choose Hide Left
    Then Left disappears and Center takes the freed space while Right stays at 280 pixels

  Scenario: Choose Show Left
    Given Use flex_none: ON is visible and Left is hidden
    When I choose Show Left
    Then Left returns at 200 pixels and Center shrinks while Right stays at 280 pixels

  Scenario: Choose Compact left
    Given the programmatic controls are visible
    When I choose Compact left
    Then Left becomes 100 pixels wide and Center grows

  Scenario: Choose Reset left
    Given I chose Compact left → 100
    When I choose Reset left
    Then Left becomes 200 pixels wide

  Scenario: Choose Compact right
    Given the right side is at its starting width
    When I choose Compact right → 80
    Then Right becomes 100 pixels wide
    And Center grows by 100 pixels while Left stays at 200 pixels

  Scenario: Choose Reset right
    Given I chose Compact right → 80
    When I choose Reset right
    Then Right returns to 200 pixels

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | The resizable panels. |
      | Nested Panels | Combines horizontal and vertical splits with constrained panel sizes. |
      | Growing Panel | A flexible panel absorbs the space left by a constrained neighbor. |
      | Flex Behavior | Compare fixed and growing panels while toggling visibility. |
      | Programmatic Resize | Panel sizes can be changed by actions as well as dragging. |

  Scenario: Compare the nested rows
    Given Nested Panels opens at full width
    When I read its panes from top to bottom
    Then Left (120px .. 300px), Center and Right share the first row
    And Left starts at 150 pixels and Right at 300 pixels
    And a second Center spans the next row above Bottom (80px .. 150px)

  Scenario: Reach the upper limit of Left 2
    Given Growing Panel has room for a 400 pixel left pane
    When I drag Left 2 past 400 pixels
    Then Left 2 stops at 400 pixels and Right (Grow) occupies the remaining space

  Scenario: Reach the lower limit of Left 2
    Given Left 2 is 400 pixels wide
    When I drag Left 2 below 200 pixels
    Then Left 2 stops at 200 pixels and Right (Grow) gains 200 pixels

  Scenario: Switch to growing side panes
    Given Flex Behavior shows Use flex_none: ON
    When I press Use flex_none: ON
    Then the control reads Use flex_none: OFF

  Scenario: Hide the growing left pane
    Given Use flex_none: OFF is visible and Right has space to grow by 100 pixels
    When I choose Hide Left with Left at 200 pixels
    Then Center and Right each gain half the freed space
    And the control reads Show Left

  Scenario: Restore the growing left pane
    Given Use flex_none: OFF is visible and Left is hidden
    When I choose Show Left
    Then Left reappears before Center and both Center and Right shrink

  Scenario: Read the programmatic controls
    Given Programmatic Resize is at its initial size
    When I read the control row
    Then Compact left → 100 and Reset left → 200 precede Compact right → 80 and Reset right → 200
    And Left and Right each occupy 200 pixels beside Center (grow)

  Scenario: Stop shrinking the fixed right pane
    Given Flex Behavior shows Use flex_none: ON with Left at 200 pixels and Right at 280 pixels
    When I drag the right divider 120 pixels toward the right edge
    Then Right stops at 200 pixels and Center gains 80 pixels
    And Left stays at 200 pixels
