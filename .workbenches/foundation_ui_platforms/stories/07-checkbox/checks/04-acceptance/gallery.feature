Feature: Checkbox in the component gallery

  Scenario: Open Checkbox
    Given I have the component gallery open
    When I open Checkbox
    Then Product updates starts clear and Remember this device starts checked
    And Without label shows a separate empty box
    And All files shows a dash with README.md checked and Cargo.toml and main.rs clear

  Scenario: Select Product updates
    Given the default pair has its initial values
    When I select Product updates
    Then both boxes are checked and the three file choices keep their values

  Scenario: Clear Remember this device
    Given the default pair has its initial values
    When I clear Remember this device
    Then both default boxes are clear

  Scenario: Press Space on the unlabeled box
    Given the unlabeled box is clear
    When I press Space on the unlabeled box
    Then that box is checked without changing the default pair

  Scenario: Select All files
    Given only README.md is checked
    When I select All files
    Then README.md, Cargo.toml and main.rs are checked and the dash becomes a check

  Scenario: Clear Cargo.toml
    Given all files are selected
    When I clear Cargo.toml
    Then All files shows a dash and only README.md and main.rs are checked

  Scenario: Clear All files
    Given all files are checked
    When I clear All files
    Then all three filenames and the group box are clear

  Scenario: Activate the disabled Checked box
    Given the Disabled row shows Checked and Unchecked
    When I activate the disabled Checked box
    Then it stays checked and unavailable

  Scenario: Activate the disabled Unchecked box
    Given the Disabled row shows Checked and Unchecked
    When I activate the disabled Unchecked box
    Then it stays clear and unavailable

  Scenario: Click Automatic updates
    Given the Labels example is visible
    When I click Automatic updates
    Then the associated box changes and “Download updates when the application is idle.” stays readable

  Scenario: Click its last line
    Given “Notify me when a new device signs in to my account” wraps across lines
    When I click its last line
    Then the same notification box changes exactly once

  Scenario: Follow the terms of service link
    Given Accept the terms is clear
    When I follow the terms of service link
    Then the destination is https://github.com and the box stays clear

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Select one or more independent options. |
      | Default | Checked and unchecked options can be mixed freely. |
      | Without label | The label can be supplied by surrounding content. |
      | Indeterminate | A group checkbox shows a dash while only some items are checked. |
      | Disabled | Both checked and unchecked values remain visible. |
      | Labels | Labels can wrap and include supporting content. |

  Scenario: Clear Product updates
    Given the default pair is checked
    When I clear Product updates
    Then only Remember this device stays checked

  Scenario: Select Remember this device again
    Given both default boxes are clear
    When I select Remember this device again
    Then Product updates stays clear and Remember this device is checked

  Scenario: Clear README.md
    Given only README.md is selected
    When I clear README.md
    Then all three files are clear and the dash disappears

  Scenario: Select Cargo.toml
    Given only README.md is selected
    When I select Cargo.toml
    Then the parent stays mixed and only main.rs remains clear

  Scenario: Select main.rs
    Given README.md and Cargo.toml are checked
    When I select main.rs
    Then All files shows a check and the three files stay checked

  Scenario: Select README.md
    Given the file group is clear
    When I select README.md
    Then only README.md is checked and the parent shows a dash

  Scenario: Select All files using Space
    Given only README.md is checked
    When I select All files using Space
    Then all three children and the parent become checked once

  Scenario: Tab past the disabled examples
    Given the last file has focus
    When I tab past the disabled examples
    Then focus moves to Automatic updates without stopping on Checked or Unchecked

  Scenario: Click Accept the terms away from its link
    Given the three long labels are clear
    When I click Accept the terms away from its link
    Then only Accept the terms gains a check and no link opens

  Scenario: Click Download updates when the application is idle.
    Given the automatic update option is checked
    When I click Download updates when the application is idle.
    Then Automatic updates clears once and both other labels stay clear

  Scenario Outline: Set Size to <size>
    Given the original example shows Medium
    When I select <size> in Size
    Then labels and their boxes use <size> while only README.md remains selected in the file group

    Examples:
      | size |
      | XSmall |
      | Small |
      | Medium |
      | Large |

  Scenario: Compare the five sections at Medium
    Given Checkbox opens at Medium in the reference window
    When I compare each section with its matching light or dark capture
    Then exactly twelve boxes appear in the five sections
    And Default and Disabled each center a pair on one row
    And Without label centers one empty square
    And the three files start 24 logical pixels to the right of All files
    And the Labels rows each span 320 logical pixels and only account wraps
    And no extra file group, missing mark or clipped label appears

  Scenario: Choose a size from one menu
    Given the toolbar shows Size: Medium
    When I open Size
    Then the menu lists XSmall, Small, Medium and Large in order
    And only Medium has a check
