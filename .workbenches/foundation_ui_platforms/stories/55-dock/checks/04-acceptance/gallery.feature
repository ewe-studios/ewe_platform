Feature: Dock in the component gallery

  Scenario: Open Dock
    Given I have the component gallery open
    When I open Dock
    Then Explorer and Search share the left group, Outline occupies the side dock and Editor and Preview occupy separate central groups
    And Terminal and Problems share the bottom dock

  Scenario: Choose Search
    Given Explorer is active
    When I choose Search
    Then the panel explains that two panels can share one tab group and Explorer remains available

  Scenario: Choose Problems
    Given Terminal is active
    When I choose Problems
    Then the bottom area reads No problems detected. without replacing the editor

  Scenario: Drag Explorer into the middle of the editor
    Given the layout is unlocked
    When I drag Explorer into the middle of the editor
    Then Explorer joins that tab group exactly once and Search remains on the left

  Scenario: Drop one tab at the edge
    Given two tabs share the center group
    When I drop one tab at the edge
    Then two adjacent groups replace the single group

  Scenario: Drag their divider
    Given two center groups are visible
    When I drag their divider
    Then one expands as the other contracts and both retain their active tabs

  Scenario: Collapse the side dock
    Given the outline dock is expanded
    When I collapse the side dock
    Then the center gains space and the dock can be reopened

  Scenario: Choose Restore layout
    Given a split arrangement is saved and one tab has moved
    When I choose Restore layout
    Then the saved groups, active tabs and divider positions return

  Scenario: Try to move a tab
    Given Lock layout is on
    When I try to move a tab
    Then the original grouping remains intact

  Scenario: Read the layout choices
    Given Options is open
    When I read the layout choices
    Then Panel style offers Auto and Tab bar
    And Lock layout, Tab close buttons, Collapsed bottom tab bar, Split divider lines and Dock toggle buttons have independent marks

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Drag tabs between groups or towards an edge to split the workspace. |

  Scenario: Compare the initial panel dimensions
    Given the default dock is visible
    When I compare the initial panel dimensions
    Then the left and right docks measure 220 and 200 pixels across
    And the bottom dock measures 160 pixels high and Preview occupies 320 pixels across

  Scenario: Read all seven tab bodies
    Given the default layout is visible
    When I read all seven tab bodies
    Then each tab displays its own complete instruction
      | Tab | Body |
      | Explorer | Drag this tab into the center to open it beside the editor. |
      | Search | Two panels can share one tab group. |
      | Outline | Side docks resize from their inner edge and collapse from the tab bar. |
      | Editor | Drop a tab near an edge to split this group. |
      | Preview | Drag the divider to resize the two center groups. |
      | Terminal | The bottom dock shares the workspace column. |
      | Problems | No problems detected. |

  Scenario: Check Dock Options
    Given Dock has just opened
    When I check Dock Options
    Then Panel style is Auto and Lock layout and Tab close buttons are clear
    And Collapsed bottom tab bar, Split divider lines and Dock toggle buttons are checked

  Scenario: Save layout
    Given Restore layout is unavailable
    When I save layout
    Then Restore layout becomes available without moving the active panels

  Scenario: Enable Tab close buttons
    Given the layout is unlocked
    When I enable Tab close buttons
    Then eligible tabs gain close crosses without changing their order

  Scenario: Disable Collapsed bottom tab bar
    Given the bottom dock is collapsed
    When I disable Collapsed bottom tab bar
    Then the collapsed bottom tab strip disappears

  Scenario: Disable Split divider lines
    Given both central groups are visible
    When I disable Split divider lines
    Then the separator line disappears and both groups retain their widths

  Scenario: Disable Dock toggle buttons
    Given the dock edges show controls
    When I disable Dock toggle buttons
    Then the edge toggles disappear without hiding the open panels
