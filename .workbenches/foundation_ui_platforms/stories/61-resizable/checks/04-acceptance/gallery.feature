Feature: Resizable in the component gallery

  Scenario: Open Resizable
    Given I have the component gallery open
    When I open Resizable
    Then Nested Panels shows Left, Center, Right and Bottom with independent dividers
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
    Given Bottom is visible
    When I drag its divider toward the bottom
    Then the bottom height stops at 80 pixels

  Scenario: Drag the bottom divider past the displayed 150 pixel limit
    Given Bottom is visible
    When I drag the bottom divider past the displayed 150 pixel limit
    Then the bottom pane can exceed 150 pixels when the window has room despite the printed range

  Scenario: Widen Left 2
    Given Growing Panel is visible
    When I widen Left 2
    Then Right absorbs the width change without overlapping the divider

  Scenario: Choose Hide Left
    Given the flexible example shows Left
    When I choose Hide Left
    Then the left pane disappears and the remaining pane fills its space

  Scenario: Choose Show Left
    Given Left is hidden
    When I choose Show Left
    Then the pane returns and the adjacent pane gives up the required space

  Scenario: Choose Compact left
    Given the programmatic controls are visible
    When I choose Compact left
    Then Left becomes 100 pixels wide and Center grows

  Scenario: Choose Reset left
    Given Left is compact
    When I choose Reset left
    Then Left becomes 200 pixels wide

  Scenario: Choose Compact right
    Given the right side is at its starting width
    When I choose Compact right
    Then Right becomes 80 pixels wide and Center grows

  Scenario: Choose Reset right
    Given Right is compact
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
