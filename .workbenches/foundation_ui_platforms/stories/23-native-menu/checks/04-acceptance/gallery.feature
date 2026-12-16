Feature: NativeMenu in the component gallery

  Scenario: Open NativeMenu
    Given I have the component gallery open
    When I open NativeMenu
    Then Builder API and Menu Items each center a 520 by 96 pixel Right-click here area
    And Dropdown centers one outlined Open Menu button below both areas
    And all menus start closed

  Scenario: Primary click in Builder API
    Given Builder API shows Right-click here with no menu open
    When I left-click the center of the builder area
    Then the menu stays closed and the NativeMenu panel remains visible

  Scenario: Primary click in Menu Items
    Given Menu Items shows Right-click here with no menu open
    When I left-click the center of the Menu Items area
    Then the menu stays closed and the NativeMenu panel remains visible

  Scenario: Right-click Right-click here
    Given the builder area is visible
    When I right-click Right-click here
    Then the menu starts four pixels right of the pointer at the same height
    And Cut, Copy and Paste precede Github, Inbox and Search (SVG bytes)
    And Github, Inbox and Search have their own symbols
    And Word Wrap reports a checked state, Disabled item is unavailable and Open Recent leads to More

  Scenario: Choose Word Wrap
    Given the builder menu is open with Word Wrap checked
    When I choose Word Wrap
    Then the menu closes without a link or a click report

  Scenario: Reopen the builder after clearing Word Wrap
    Given I cleared Word Wrap in the builder and the menu closed
    When I right-click the builder area
    Then Word Wrap is clear

  Scenario: Open More
    Given Open Recent is expanded
    When I open More
    Then project-c and project-d appear inside More
    And Select All stays at the top level

  Scenario: Open its Edit menu
    Given the second example is visible
    When I open its Edit menu
    Then Copy and Paste precede a separator and Share without Cut or icons
    And the Share submenu is closed

  Scenario: Expand Share
    Given the Edit menu shows Copy and Paste above a separator and Share
    When I expand Share
    Then Email appears above Message in the submenu

  Scenario: Choose Email
    Given the Share submenu shows Email above Message
    When I choose Email
    Then both menu levels close without a link or a click report

  Scenario: Choose Open Menu
    Given Dropdown is visible
    When I choose Open Menu
    Then the menu aligns with the left edge eight pixels below the button
    And Word Wrap starts checked

  Scenario: Dismiss Dropdown
    Given the Dropdown menu is open with Word Wrap checked
    When I press Escape
    Then the menu closes without a link or a click report
    And the NativeMenu panel remains visible

  Scenario: Inspect the builder after dismissal
    Given I dismissed Dropdown with Escape while Word Wrap was checked
    When I right-click the builder area
    Then Word Wrap remains checked

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A menu rendered by the operating system. Unlike `PopupMenu`, it is drawn by the OS and can extend beyond the window bounds — useful for small windows. |
      | Builder API | Supports disabled items, checked states, and submenus. |
      | Menu Items | Existing GPUI menu definitions can be reused directly. |
      | Dropdown | A native menu can open from any anchored control. |

  Scenario: Clear Word Wrap in the builder
    Given the builder menu starts with Word Wrap checked
    When I clear Word Wrap in the builder
    Then the menu closes without a link or a click report

  Scenario: Inspect Dropdown after clearing Word Wrap
    Given I cleared Word Wrap in the builder and the menu closed
    When I click Open Menu
    Then Dropdown shows Word Wrap clear without a separate click report

  Scenario: Enable Word Wrap in Dropdown
    Given Word Wrap is clear in Dropdown
    When I enable Word Wrap in Dropdown
    Then Dropdown closes without a link or a click report

  Scenario: Inspect the builder after enabling Word Wrap
    Given I enabled Word Wrap in Dropdown and the menu closed
    When I right-click the builder area
    Then Word Wrap is checked

  Scenario: Inspect the first level of Open Recent
    Given the builder menu is open
    When I expand Open Recent
    Then project-a and project-b precede a separator and More
    And Select All follows the final separator in the parent menu

  Scenario: Open Github once
    Given Dropdown shows the demo menu
    When I choose Github
    Then the menu closes and requests https://github.com once

  Scenario: Reject Disabled item from the keyboard
    Given the builder menu shows Disabled item unavailable and Word Wrap checked
    And no submenu is open and no link or report exists
    When I request keyboard activation of Disabled item
    Then the host rejects activation and the builder menu remains open
    And Disabled item stays unavailable and Word Wrap remains checked
    And no submenu, link or report appears

  Scenario: Reject Disabled item from the pointer
    Given the builder menu remains open after the rejected keyboard activation
    And Disabled item is unavailable and Word Wrap is checked
    And no submenu is open and no link or report exists
    When I click the center of Disabled item
    Then the builder menu remains open without a submenu
    And Disabled item stays unavailable and Word Wrap remains checked
    And no link or report appears
