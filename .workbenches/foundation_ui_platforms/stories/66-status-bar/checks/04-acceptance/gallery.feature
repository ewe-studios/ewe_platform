Feature: StatusBar in the component gallery

  Scenario: Open StatusBar
    Given I have the component gallery open
    When I open StatusBar
    Then Editor shows main, a green circled check with 0 and blue Info with 2 on the left
    And Github precedes main and a vertical separator follows main
    And Ln 12, Col 34, a vertical separator, UTF-8 and Rust remain on the right
    And the center stays empty without toggle or reset commands

  Scenario: Hover over main
    Given Editor shows main beside Github without a hint or notification
    When I hover over main
    Then the hint reads Git branch
    And main stays visible without a notification

  Scenario: Hover over the line position
    Given Editor shows Ln 12, Col 34 without a hint or notification
    When I hover over Ln 12, Col 34
    Then the hint reads Go to Line/Column
    And Ln 12, Col 34 stays visible without a notification

  Scenario: Read its groups
    Given Application shows the status bar before any interaction
    When I read the bar from left to right
    Then Check precedes Connected at the start
    And the progress ring precedes Syncing… between the pinned groups
    And All changes saved precedes Bell and 3 at the end
    And no notification appears

  Scenario: Click Connected
    Given Application shows Check beside Connected
    And no notification is visible
    When I click Connected
    Then no notification appears
    And Check stays beside Connected after the next redraw

  Scenario: Click All changes saved
    Given Application shows All changes saved before Bell and 3
    And no notification is visible
    When I click All changes saved
    Then no notification appears
    And All changes saved stays before Bell and 3 after the next redraw

  Scenario: Click Syncing…
    Given Application shows a 45 percent ring before Syncing…
    And no notification is visible
    When I click Syncing…
    Then no notification appears
    And the ring stays at 45 percent before Syncing… after the next redraw

  Scenario: Click the Info count
    Given Editor shows blue Info beside 2
    And no notification is visible
    When I click the Info count
    Then no notification appears
    And blue Info stays beside 2 after the next redraw

  Scenario: Click the CircleCheck count
    Given Editor shows green CircleCheck beside 0
    And no notification is visible
    When I click the CircleCheck count
    Then no notification appears
    And green CircleCheck stays beside 0 after the next redraw

  Scenario: Hover over the count
    Given Application shows Bell beside 3 without a hint or notification
    When I hover over the count
    Then the hint reads 3 notifications
    And the count stays at 3 without a notification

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
