Feature: Breadcrumb in the component gallery

  Scenario: Open Breadcrumb
    Given I have the component gallery open
    When I open Breadcrumb
    Then Default reads Home, Documents, Projects with Projects current
    And Interactive adds Current after Projects and separates each level once
    And no Selected report appears until an active item is chosen

  Scenario: Choose Home
    Given the interactive trail is visible
    When I choose Home
    Then no selection report appears and the four levels stay in order

  Scenario: Choose Documents
    Given no selection report appears
    When I choose Documents
    Then the report changes to Selected: Documents

  Scenario: Choose Projects
    Given Documents is selected
    When I choose Projects
    Then the report changes to Selected: Projects

  Scenario: Activate Current
    Given Projects is selected
    When I activate Current
    Then the report changes to Selected: Current and Current stays last

  Scenario: Choose Home again
    Given the report reads Selected: Documents
    When I choose Home again
    Then the report still reads Selected: Documents

  Scenario: Click Documents in Default
    Given the report reads Selected: Projects
    When I click Documents in Default
    Then the report stays Selected: Projects and both trails retain their original order

  Scenario: Count the separators
    Given the page reads left to right
    When I count the separators
    Then two right chevrons separate Default and three separate Interactive
    And Projects ends Default and Current ends Interactive without a trailing separator

  Scenario: Switch to right-to-left layout
    Given the global direction control is available and the labels read left to right
    When I switch to right-to-left layout
    Then Home starts at the right edge and chevrons point left toward the current item

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A breadcrumb navigation element that shows the current location in a hierarchy. |
      | Default | Shows the current location in a hierarchy. |
      | Interactive | Earlier levels can respond to navigation clicks. |
