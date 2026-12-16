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
    And Plus sits beside Projects above Design Engineering without a tooltip

  Scenario: Choose Google Inc.
    Given Sales and Marketing is selected and the organization chooser is open
    When I choose Google Inc.
    Then Company Name and Enterprise stay visible and Sales and Marketing stays selected

  Scenario: Expand Playground
    Given Playground is collapsed
    When I expand Playground
    Then History, Starred and Settings appear under Playground in that order
    And the History switch is off

  Scenario: Expand Models
    Given Playground is selected and Models is collapsed
    When I press the Models disclosure arrow
    Then Genesis, Explorer and Quantum appear together in order with Quantum disabled
    And the Playground selection stays unchanged

  Scenario: Choose Tutorial
    Given Documentation is open
    When I choose Tutorial
    Then the breadcrumb shows Documentation then Tutorial and the dashboard heading reads Documentation
    And Tutorial alone is selected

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
    Given Playground is selected in the expanded left sidebar in Icon mode
    When I collapse it
    Then the rail measures 48 pixels and hides labels, suffixes and children
    And the Playground icon stays selected and the breadcrumb ends at Playground

  Scenario: Collapse the sidebar
    Given Tutorial is selected under Documentation in Offcanvas mode
    When I collapse the sidebar
    Then the navigation releases its full width and its rows disappear
    And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Scenario: Select Fixed mode
    Given Sales and Marketing is selected in the collapsed left icon rail
    When I select Fixed mode
    Then the sidebar measures 220 pixels and the toggle and divider disappear
    And Sales and Marketing remains selected

  Scenario: Enable Right Side
    Given Tutorial is selected under Documentation in the expanded left sidebar in Icon mode
    When I enable Right Side
    Then the expanded navigation moves to the right at 220 pixels
    And Tutorial remains selected under Documentation

  Scenario: Open the dynamic branch
    Given Dynamic Children is on and Design Engineering is closed
    And Sales and Marketing is selected
    When I press the Design Engineering disclosure arrow
    Then Child A and Child B appear beneath Design Engineering in order
    And Sales and Marketing stays selected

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
    Given Click to Open is enabled and Documentation is closed
    And Models is closed and the breadcrumb reads Breadcrumb, Home, Models, Genesis
    When I activate the Documentation row
    Then Documentation opens with Introduction, Get Started, Tutorial and Changelog in order
    And the disclosure arrow points down
    And Documentation alone is selected
    And the breadcrumb reads Breadcrumb, Home, Documentation
    And the dashboard heading reads Documentation

  Scenario: Clear the selected child
    Given the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I choose Documentation in the breadcrumb
    Then the breadcrumb reads Breadcrumb, Home, Documentation without Tutorial

  Scenario: Return to Playground
    Given the breadcrumb ends at Documentation without a child
    When I choose Home
    Then the dashboard heading reads Playground and the breadcrumb reads Breadcrumb, Home, Playground

  Scenario: Keep Documentation open on the second activation
    Given Click to Open is enabled and Documentation is selected after its first activation
    And Introduction, Get Started, Tutorial and Changelog are visible in order under Documentation
    And the breadcrumb reads Breadcrumb, Home, Documentation
    When I activate the Documentation row again
    Then Documentation stays open with Introduction, Get Started, Tutorial and Changelog in order
    And the disclosure arrow still points down
    And Documentation alone stays selected
    And the breadcrumb still reads Breadcrumb, Home, Documentation
    And the dashboard heading still reads Documentation

  Scenario: Name the Projects action
    Given Playground is selected and the Projects header has no tooltip
    When I hover over Plus beside Projects
    Then exactly one tooltip reads "New Project"
    And Playground remains selected without a project name prompt

  Scenario: Dismiss the Projects tooltip
    Given the New Project tooltip is visible beside Plus and Playground is selected
    When I move the pointer to the Active projects value
    Then the tooltip disappears
    And Playground stays selected without a project name prompt

  Scenario: Activate Plus
    Given Design Engineering is selected and Projects shows Plus
    When I click Plus
    Then no project name prompt or new project row appears
    And Design Engineering stays selected

  Scenario: Open the History context menu
    Given Playground is selected and History has focus
    When I press Shift and F10 together
    Then the context menu reads "This is a label"
    And Playground stays selected

  Scenario: Reject Quantum
    Given Explorer is selected under Models and Quantum is disabled
    When I click Quantum
    Then Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

  Scenario: Reject Travel
    Given Explorer is selected under Models and Travel is disabled
    When I click Travel
    Then Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

  Scenario: Share the first child switch
    Given Tutorial is selected and Playground, Models, Documentation and Settings are open
    And the History, Genesis, Introduction and General switches are off
    When I turn on the History switch
    Then the History, Genesis, Introduction and General switches are on
    And Tutorial stays selected under Documentation

  Scenario: Choose Sales and Marketing from the rail
    Given the left icon rail shows Playground selected
    When I activate the Sales and Marketing icon
    Then the Sales and Marketing icon alone is selected
    And the breadcrumb reads Breadcrumb, Home, Sales and Marketing

  Scenario: Reopen the left icon rail
    Given the left icon rail shows Sales and Marketing selected
    When I press the sidebar toggle
    Then the left sidebar measures 220 pixels and shows Sales and Marketing selected

  Scenario: Reopen Offcanvas
    Given the navigation is hidden in Offcanvas mode and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I press the sidebar toggle
    Then the sidebar measures 220 pixels and shows Tutorial selected under Documentation
    And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Scenario: Collapse on the right
    Given Tutorial is selected under Documentation in the expanded right sidebar in Icon mode
    When I press the sidebar toggle
    Then the right rail measures 48 pixels and hides Tutorial
    And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Scenario: Reopen on the right
    Given the right icon rail is collapsed and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I press the sidebar toggle
    Then the right sidebar measures 220 pixels and shows Tutorial selected under Documentation
    And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Scenario: Activate Child A
    Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
    When I activate Child A
    Then Sales and Marketing stays selected and Child A stays unselected

  Scenario: Activate Child B
    Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
    When I activate Child B
    Then Sales and Marketing stays selected and Child B stays unselected

  Scenario: Remove the generated children
    Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
    When I disable Dynamic Children
    Then both generated rows disappear and Sales and Marketing stays selected

  Scenario: Enable Dynamic Children
    Given Sales and Marketing is selected and Dynamic Children is off
    When I enable Dynamic Children
    Then Design Engineering opens with Child A and Child B in order
    And Sales and Marketing stays selected

  Scenario: Reject focus inside the hidden sidebar
    Given Offcanvas hides the navigation and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I try to focus Tutorial
    Then Tutorial receives no focus and the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial
