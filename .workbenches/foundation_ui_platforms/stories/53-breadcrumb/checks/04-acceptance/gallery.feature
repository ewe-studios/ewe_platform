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

  Scenario: Read the available links
    Given both paths are visible
    When I inspect the link names
    Then only Interactive exposes links named Documents, Projects and Current
    And neither section shows a Reset button

  Scenario: Choose Home in Default
    Given no selection report appears
    When I click Home in Default
    Then no report appears

  Scenario: Choose Projects in Default
    Given no selection report appears
    When I click Projects in Default
    Then no report appears

  Scenario: Switch the theme
    Given I see both paths
    When I change the theme
    Then each path stays centered in its own frame
    And only Projects in Default and Current in Interactive use the foreground color
    And muted chevrons point to the next label

  Scenario: Compare the path text with its background
    Given both trails appear in their initial frames
    When I compare each label with its own frame
    Then Projects in Default has stronger contrast than Home and Documents
    And Current in Interactive has stronger contrast than Home, Documents and Projects
    And no label has its own button border or contrasting fill
