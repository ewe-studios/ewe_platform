Feature: Sidebar in the component gallery

  Scenario: Open Sidebar
    Given I have the component gallery open
    When I open Sidebar
    Then Company Name and Enterprise identify the organization
    And Platform groups Playground, Models, Documentation and Settings
    And Projects includes Design Engineering, Sales and Marketing and Travel
    And Jason Lee appears in the footer
    And only Playground is selected and open on the left
    And the breadcrumb reads Breadcrumb, Home, Playground
    And the heading reads Playground above "A quick view of your workspace activity."
    And Travel is disabled and no Research project appears
    And Plus shows New Project on hover and opens no prompt

  Scenario: Choose Google Inc.
    Given Sales and Marketing is selected and the organization chooser is open
    When I choose Google Inc.
    Then Company Name and Enterprise stay visible and Sales and Marketing stays selected

  Scenario: Expand Playground
    Given Playground is collapsed
    When I expand Playground
    Then History, Starred and Settings appear under Playground in that order
    And History has an off switch and its context menu reads "This is a label"

  Scenario: Expand Models
    Given Models is collapsed
    When I expand Models
    Then Genesis, Explorer and Quantum appear together in order with Quantum disabled
    And activating Quantum or Travel leaves Explorer selected after I select Explorer

  Scenario: Choose Tutorial
    Given Documentation is open
    When I choose Tutorial
    Then the breadcrumb shows Documentation then Tutorial and the dashboard heading reads Documentation
    And toggling the first child switch keeps Tutorial selected and updates the History switch

  Scenario: Read its children
    Given Settings is open
    When I read its children
    Then General, Team, Billing and Limits appear under Settings in that order

  Scenario: Read the workspace figures
    Given the dashboard shows three equal cards in one row
    When I read the workspace figures
    Then Active projects shows 12 and +2 this week
    And Team members shows 28 and 4 online
    And Tasks completed shows 84% and +6% this month

  Scenario: Read Today
    Given Recent activity is visible
    When I read Today
    Then I see exactly these rows in order
      | Title | Time |
      | Design review completed | 12 minutes ago |
      | Project brief updated | 1 hour ago |
      | Maya joined the workspace | 3 hours ago |

  Scenario: Collapse it
    Given the sidebar is expanded in Icon mode
    When I collapse it
    Then the rail measures 48 pixels and hides labels, suffixes and children
    And I can select Sales and Marketing by icon and reopen with that selection

  Scenario: Collapse the sidebar
    Given Tutorial is selected under Documentation in Offcanvas mode
    When I collapse the sidebar
    Then the navigation releases its full width and cannot receive focus
    And reopening restores Documentation and Tutorial at 220 pixels

  Scenario: Select Fixed mode
    Given the sidebar is collapsed
    When I select Fixed mode
    Then the sidebar measures 220 pixels and the toggle and divider disappear

  Scenario: Enable Right Side
    Given Tutorial is selected under Documentation on the left
    When I enable Right Side
    Then the navigation moves to the right and Tutorial remains selected under Documentation after I collapse and reopen it

  Scenario: Open the dynamic branch
    Given Dynamic Children is on
    When I open the dynamic branch
    Then Child A and Child B appear beneath Design Engineering in order
    And neither child changes the current route
    And disabling Dynamic Children removes both rows

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Sidebar | A composable, themeable and customizable sidebar component. |

  Scenario: Open the company menu
    Given the company control is visible
    When I open the company menu
    Then Twitter Inc., Meta Platforms and Google Inc. appear in order

  Scenario: Expand Documentation
    Given Documentation is closed and Click to Open is enabled
    When I activate Documentation twice
    Then Introduction, Get Started, Tutorial and Changelog appear in order

  Scenario: Clear the selected child
    Given the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I choose Documentation in the breadcrumb
    Then the breadcrumb reads Breadcrumb, Home, Documentation without Tutorial

  Scenario: Return to Playground
    Given the breadcrumb ends at Documentation without a child
    When I choose Home
    Then the dashboard heading reads Playground and the breadcrumb reads Breadcrumb, Home, Playground
