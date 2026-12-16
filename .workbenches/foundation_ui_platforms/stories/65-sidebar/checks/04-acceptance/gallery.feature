Feature: Sidebar in the component gallery

  Scenario: Open Sidebar
    Given I have the component gallery open
    When I open Sidebar
    Then Company Name and Enterprise identify the organization
    And Platform groups Playground, Models, Documentation and Settings
    And Projects includes Design Engineering, Sales and Marketing and Travel
    And Jason Lee appears in the footer

  Scenario: Choose Google Inc.
    Given the organization chooser is open
    When I choose Google Inc.
    Then Company Name and Enterprise stay visible and the active project stays selected

  Scenario: Expand Playground
    Given Playground is collapsed
    When I expand Playground
    Then History, Starred and Settings appear under Playground

  Scenario: Expand Models
    Given Models is collapsed
    When I expand Models
    Then Genesis, Explorer and Quantum appear together with Quantum disabled

  Scenario: Choose Tutorial
    Given Documentation is open
    When I choose Tutorial
    Then the breadcrumb shows Documentation then Tutorial and the dashboard heading reads Documentation

  Scenario: Read its children
    Given Settings is open
    When I read its children
    Then General, Team, Billing and Limits appear under Settings in that order

  Scenario: Read the workspace figures
    Given the dashboard is visible
    When I read the workspace figures
    Then Active projects shows 12 and +2 this week
    And Team members shows 28 and 4 online
    And Tasks completed shows 84% and +6% this month

  Scenario: Read Today
    Given Recent activity is visible
    When I read Today
    Then Design review completed is 12 minutes old, Project brief updated is 1 hour old and Maya joined 3 hours ago

  Scenario: Collapse it
    Given the sidebar is expanded in Icon mode
    When I collapse it
    Then the icons remain usable while the text labels disappear

  Scenario: Collapse the sidebar
    Given the sidebar is in Offcanvas mode
    When I collapse the sidebar
    Then the sidebar leaves the content area until reopened

  Scenario: Try to collapse it
    Given the sidebar is in Fixed mode
    When I try to collapse it
    Then the sidebar stays visible

  Scenario: Enable Right Side
    Given the sidebar is on the left
    When I enable Right Side
    Then the navigation moves to the right and the selected item remains current

  Scenario: Open the dynamic branch
    Given Dynamic Children is on
    When I open the dynamic branch
    Then Child A and Child B appear beneath their parent

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A composable, themeable and customizable sidebar component. |

  Scenario: Open the company menu
    Given the company control is visible
    When I open the company menu
    Then Twitter Inc., Meta Platforms and Google Inc. appear in order

  Scenario: Expand Documentation
    Given Documentation is closed
    When I expand Documentation
    Then Introduction, Get Started, Tutorial and Changelog appear in order

  Scenario: Clear the selected child
    Given the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
    When I choose Documentation in the breadcrumb
    Then the breadcrumb reads Breadcrumb, Home, Documentation without Tutorial

  Scenario: Return to Playground
    Given the breadcrumb ends at Documentation without a child
    When I choose Home
    Then the dashboard heading reads Playground and the breadcrumb reads Breadcrumb, Home, Playground
