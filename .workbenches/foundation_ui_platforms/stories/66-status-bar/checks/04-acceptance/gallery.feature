Feature: StatusBar in the component gallery

  Scenario: Open StatusBar
    Given I have the component gallery open
    When I open StatusBar
    Then Editor shows main, a green circled check with 0 and blue Info with 2 on the left
    And Github precedes main and a vertical separator follows main
    And Ln 12, Col 34, a vertical separator, UTF-8 and Rust remain on the right
    And the center stays empty without toggle or reset commands

  Scenario: Read its tooltip
    Given Editor shows main and Ln 12, Col 34
    When I hover over each command in turn
    Then main shows Git branch
    And Ln 12, Col 34 shows Go to Line/Column
    And neither hover sends a notification

  Scenario: Read its groups
    Given the application status is visible
    When I click each static status label
    Then Check precedes Connected at the start
    And the progress ring precedes Syncing… between the pinned groups
    And All changes saved precedes Bell and 3 at the end
    And no notification appears

  Scenario: Hover over the count
    Given the notification action is visible
    When I hover over the count
    Then the hint reads 3 notifications

  Scenario: Compare the five rows
    Given the alignment examples are visible
    When I compare the five rows
    Then a lone center starts at the left and a center with only a left neighbor moves to the end
    And a center with only a right neighbor stays at the start and a center with both neighbors stays centered
    And the fifth row shows Left and Right without center content

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A horizontal bar with left/center/right regions, usually placed at the bottom. |
      | Editor | Places repository state on the left and document state on the right. |
      | Application | Combines connectivity, progress, save state, and notifications. |
      | Alignment | Center content adapts when either side is empty or populated. |

  Scenario: Click main
    Given the branch reads main
    When I click main
    Then the notification reads Switch branch

  Scenario: Click the line position
    Given the line position reads Ln 12, Col 34
    When I click the line position
    Then the notification reads Go to Line/Column

  Scenario: Inspect Syncing…
    Given the application bar is visible
    When I inspect Syncing…
    Then the progress ring stays at 45% while the notification count stays at 3

  Scenario: Activate UTF-8
    Given the status bars are visible
    When I press UTF-8
    Then the notification reads Select encoding

  Scenario: Activate Rust
    Given the status bars are visible
    When I press Rust
    Then the notification reads Select language

  Scenario: Activate the Bell beside 3
    Given the status bars are visible
    When I press the Bell beside 3
    Then the notification reads 3 notifications

  Scenario: Read the alignment captions
    Given Alignment is visible
    When I read the first four center labels
    Then the captions appear in this order
      | Caption |
      | Center only → start-aligned |
      | Center → end (only left) |
      | Center → start (only right) |
      | Center → centered (left + right) |
