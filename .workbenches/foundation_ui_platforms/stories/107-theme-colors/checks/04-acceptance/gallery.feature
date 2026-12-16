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
    Then Primary keeps Active Background, Background, Foreground and Hover Background
    And Sidebar keeps only Primary Background and Primary Foreground
    And no other category remains

  Scenario: Clear Search
    Given the search has text
    When I clear Search
    Then all original color groups return without changing the theme

  Scenario: Search for a displayed color value
    Given the value filter is off
    When I search for "#000000"
    Then only Global Overlay "#0000000d" and Tab Background "#00000000" remain

  Scenario: Search without the leading hash
    Given the value filter is off
    When I search for "0000000d"
    Then only Global Overlay "#0000000d" remains

  Scenario: Copy the swatch
    Given Global Overlay shows "#0000000d"
    When I copy the swatch
    Then the clipboard reads "#0000000d" and the notification reads "Copied #0000000d to clipboard"

  Scenario: Disable Inherited Colors
    Given I search for switch with Inherited Colors on and see Thumb with a dot
    When I disable Inherited Colors
    Then Thumb disappears and only Switch Background "#d4d4d4" remains

  Scenario: Choose a different theme
    Given the theme menu is open
    When I choose Default Dark
    Then Global Background reads "#0a0a0a" and the window stays light
    And only Default Light has the active Check in the reopened list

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
    Given I select Global Overlay in Default Light
    When I choose Filter By Value from its context menu
    Then only Global Overlay "#0000000d" remains and transparent Tab Background is absent

  Scenario: Choose Show All Values from the context menu
    Given I search for Global and filter by the Overlay value
    When I choose Show All Values from the context menu
    Then all six Global entries return without other categories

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

  Scenario: Search without matches
    Given I view Default Light
    When I search for "zzzzzz"
    Then both panes have zero groups and Default Light stays active

  Scenario: Compare all samples
    Given I view Default Light with both options clear
    When I scroll through the sample pane
    Then the 20 groups and 81 names and values match visuals.md in reading order
    And no extra group or sample follows

  Scenario: Read the category search prompt
    Given I have the component gallery open
    When I open Theme Colors
    Then the category input has an empty value and the exact placeholder "Search..."

  Scenario: Compare exposed checker squares
    Given Default Light shows alternating 12 pixel squares behind Global
    When I scroll the sample pane to Warning
    Then the same pale gray and white squares alternate across both rows and columns
    And the upper left square inside the border stays pale gray
