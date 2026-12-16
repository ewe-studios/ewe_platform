Feature: NativeMenu in the component gallery

  Scenario: Open NativeMenu
    Given I have the component gallery open
    When I open NativeMenu
    Then Builder API and Menu Items each center a 520 by 96 pixel Right-click here area
    And Dropdown centers one outlined Open Menu button below both areas
    And a primary click on either context area leaves the menu closed

  Scenario: Right-click Right-click here
    Given the builder area is visible
    When I right-click Right-click here
    Then the menu starts four pixels right of the pointer at the same height
    And Cut, Copy and Paste precede Github, Inbox and Search (SVG bytes)
    And Github, Inbox and Search have their own symbols
    And Word Wrap reports a checked state, Disabled item is unavailable and Open Recent leads to More

  Scenario: Choose Word Wrap
    Given the native menu is open
    When I choose Word Wrap
    Then its check changes the next time the menu opens

  Scenario: Open More
    Given Open Recent is expanded
    When I open More
    Then project-c and project-d appear inside More
    And Select All stays at the top level

  Scenario: Open its Edit menu
    Given the second example is visible
    When I open its Edit menu
    Then Copy and Paste precede a separator and Share without Cut or icons
    And Share offers Email and Message

  Scenario: Choose Open Menu
    Given Dropdown is visible
    When I choose Open Menu
    Then the menu aligns with the left edge eight pixels below the button
    And Escape closes it without changing Word Wrap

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
    Then the next Dropdown menu shows Word Wrap clear without a separate click report

  Scenario: Enable Word Wrap in Dropdown
    Given Word Wrap is clear in Dropdown
    When I enable Word Wrap in Dropdown
    Then the next builder menu shows Word Wrap checked

  Scenario: Inspect the first level of Open Recent
    Given the builder menu is open
    When I expand Open Recent
    Then project-a and project-b precede a separator and More
    And Select All follows the final separator in the parent menu

  Scenario: Open Github once
    Given Dropdown shows the demo menu
    When I choose Github
    Then the menu closes and requests https://github.com once

  Scenario: Reject Disabled item
    Given the builder menu shows Word Wrap checked
    When I try Disabled item with the keyboard and pointer
    Then the check stays set and no link or report appears
