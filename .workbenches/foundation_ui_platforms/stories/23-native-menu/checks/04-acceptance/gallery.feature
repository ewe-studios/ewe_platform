Feature: NativeMenu in the component gallery

  Scenario: Open NativeMenu
    Given I have the component gallery open
    When I open NativeMenu
    Then Builder API, Menu Items and Dropdown show separate triggers

  Scenario: Right-click Right-click here
    Given the builder area is visible
    When I right-click Right-click here
    Then Cut, Copy and Paste precede Github, Inbox and Search (SVG bytes)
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
    Then Share offers Email and Message

  Scenario: Choose Open Menu
    Given Dropdown is visible
    When I choose Open Menu
    Then the native menu anchors to that control and closes on Escape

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
