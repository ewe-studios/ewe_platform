Feature: ThemeColors in the component gallery

  Scenario: Open Theme Colors
    Given I have the component gallery open
    When I open Theme Colors
    Then a category panel with Search sits beside the color samples
    And the first headings are Global, Primary, Secondary, Accent and Base without a Structure heading
    And Global includes the Background and Foreground entries

  Scenario: Choose Expand All
    Given the categories are collapsed
    When I choose Expand All
    Then nested color names become visible and each swatch retains its value

  Scenario: Choose Collapse All
    Given the tree is expanded
    When I choose Collapse All
    Then nested rows hide while the parent categories remain available

  Scenario: Search for Primary
    Given the viewer contains Primary colors
    When I search for Primary
    Then matching entries remain with their category context and unrelated names are filtered out

  Scenario: Clear Search
    Given the search has text
    When I clear Search
    Then all original color groups return without changing the theme

  Scenario: Search for a displayed color value
    Given the value filter is on
    When I search for a displayed color value
    Then only swatches with that value remain

  Scenario: Copy the swatch
    Given one swatch shows a hexadecimal value
    When I copy the swatch
    Then pasting gives that exact value and the confirmation repeats it

  Scenario: Disable Inherited Colors
    Given inherited colors are visible
    When I disable Inherited Colors
    Then inherited entries disappear while explicit entries retain their values

  Scenario: Choose a different theme
    Given the theme menu is open
    When I choose a different theme
    Then the sample colors preview the choice while the surrounding window keeps its active theme

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A color theme viewer to explore colors organized by categories. |

  Scenario: Choose Set Theme
    Given a different theme is in preview
    When I choose Set Theme
    Then the surrounding window adopts the preview and the active mark moves to that theme

  Scenario: Inspect Inherited Colors and Expand All
    Given the initial options are visible
    When I inspect Inherited Colors and Expand All
    Then both choices start clear

  Scenario: Clear Expand All
    Given Expand All is checked
    When I clear Expand All
    Then the menu check disappears and the categories collapse

  Scenario: Hover over that swatch
    Given the right-hand swatch shows a hexadecimal value
    When I hover over that swatch
    Then a Copy icon appears beside that value

  Scenario: Activate its Copy icon
    Given a swatch shows #ffffff
    When I activate its Copy icon
    Then the clipboard reads #ffffff and the icon changes briefly to Check
    And the notification reads Copied #ffffff to clipboard

  Scenario: Choose Filter By Value from its context menu
    Given the selected leaf has a color value
    When I choose Filter By Value from its context menu
    Then only rows matching that full value remain

  Scenario: Choose Show All Values from the context menu
    Given the color filter is active
    When I choose Show All Values from the context menu
    Then the full-value filter clears and any text search remains active

  Scenario: Compare the category and sample panes
    Given Default Light is selected at the reference window width
    When I inspect the two panes
    Then the 300 pixel category pane begins with Search and the samples sit on a checkerboard
    And each sample occupies a 220 pixel column with its color name and value

  Scenario: Read the final categories
    Given Default Light is selected with Inherited Colors off and no filter
    When I scroll to the bottom of the sample pane
    Then Tab Bar, Table and Warning appear in that order
    And Warning contains Background and Foreground
