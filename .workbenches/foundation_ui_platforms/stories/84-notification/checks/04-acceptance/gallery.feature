Feature: Notification in the component gallery

  Background:
    Given I run each example separately in Local and signed Server modes

  Scenario: Open Notification
    Given I have the component gallery open
    When I open Notification
    Then Placement and Max items precede Default, Types, Title and description, Unique, Keyed, Action and Lifecycle
    And Placement per notification, System notification, Custom content and Manual close follow
    And the toolbar reads “Placement: TopRight” and “Max items: 10”
    And the notice area is empty
    And both type rows use distinct cyan, green, amber and red fills in that order

  Scenario: Choose Show Notification
    Given the notification area is empty
    When I choose Show Notification
    Then one notice reads This is a notification. without moving focus

  Scenario: Choose Info in Types
    Given Types is visible
    When I choose Info in Types
    Then the information notice reads “You have been saved file successfully.”

  Scenario: Choose Success
    Given the type choices are visible
    When I choose Success
    Then the success notice reads “We have received your payment successfully.”

  Scenario: Choose Warning
    Given the type choices are visible
    When I choose Warning
    Then the warning reads “The network is not stable, please check your connection.”

  Scenario: Choose Error
    Given the type choices are visible
    When I choose Error
    Then the error reads “There have some error occurred. Please try again later.”

  Scenario: Choose Info in Title and description
    Given Title and description is visible with an empty TopRight stack
    And the pointer and keyboard focus are outside the stack
    When I choose Info in Title and description
    Then one notice enters at TopRight
    And after 400 milliseconds its Info icon aligns with “All changes saved”
    And the detail reads “Your changes have been saved to the cloud and will sync across all of your devices.”
    And no other notice appears
    And after five active seconds and the 200 millisecond exit the stack is empty

  Scenario: Choose Success in Title and description
    Given Title and description is visible with an empty TopRight stack
    And the pointer and keyboard focus are outside the stack
    When I choose Success in Title and description
    Then one notice enters at TopRight
    And after 400 milliseconds its CircleCheck icon aligns with “Payment received”
    And the detail reads “Your payment of $99.00 was processed and a receipt has been emailed to you.”
    And no other notice appears
    And after five active seconds and the 200 millisecond exit the stack is empty

  Scenario: Choose Warning in Title and description
    Given Title and description is visible with an empty TopRight stack
    And the pointer and keyboard focus are outside the stack
    When I choose Warning in Title and description
    Then one notice enters at TopRight
    And after 400 milliseconds its TriangleAlert icon aligns with “Connection unstable”
    And the detail reads “Your network connection is unstable. Some changes may take longer to save.”
    And no other notice appears
    And after five active seconds and the 200 millisecond exit the stack is empty

  Scenario: Choose Error in Title and description
    Given Title and description is visible with an empty TopRight stack
    And the pointer and keyboard focus are outside the stack
    When I choose Error in Title and description
    Then one notice enters at TopRight
    And after 400 milliseconds its CircleX icon aligns with “Request failed”
    And the detail reads “We couldn't reach the server. Check your internet connection and try again.”
    And no other notice appears
    And after five active seconds and the 200 millisecond exit the stack is empty

  Scenario: Show the same unique notification again
    Given a unique notification is visible
    When I show the same unique notification again
    Then exactly one Info notice reads “This is a unique notification.”

  Scenario: Show B Notification
    Given an A notification is visible
    When I show B Notification
    Then I see “This is A unique notification.” and “This is B unique notification.” once each
    And A starts 14 pixels below B in the collapsed TopRight stack

  Scenario: Expand both keyed notices
    Given B is newest and A starts 14 pixels below B in the collapsed TopRight stack
    When I hover the stack
    Then B stays at the top
    And a 14 pixel gap separates its bottom border from the top border of A

  Scenario: Show A again
    Given B is newest and both keyed notices are visible
    When I show A again
    Then only the A notice is replaced
    And A is newest with one notice per key

  Scenario Outline: Keep the replacement for key <key> at limit one
    Given I show A and B and repeat the notice for key <key>
    When I choose 1 in Max items
    Then only the notice for key <key> remains visible

    Examples:
      | key |
      | A   |
      | B   |

  Scenario: Restore both keyed notices
    Given Max items is 1 after A replaced the older A
    And A is visible and B is hidden
    When I choose 2 in Max items
    Then A and B appear once each with A newest

  Scenario: Show B again
    Given A is newest and both keyed notices are visible
    When I show B again
    Then only the B notice is replaced
    And B is newest with one notice per key

  Scenario: Choose Retry
    Given Notification with Title shows “Uh oh! Something went wrong.” and “There was a problem with your request.”
    When I choose Retry
    Then the notification disappears without a visible retry result

  Scenario: Click its body
    Given Click vs Close is open
    When I click its body
    Then the notice disappears and the body handler fires once
    And the close handler fires once after dismissal without an on-screen report

  Scenario: Use its close button
    Given Click vs Close is open
    When I use its close button
    Then the notification disappears without an on-screen action report
    And only the close handler fires once

  Scenario: Fill the selected capacity with the newest notices
    Given the stack has reached its selected maximum
    When I show another distinct notice
    Then the newest active notices fill the selected limit after the transition

  Scenario: Show another distinct notice
    Given Max items is 2 and B is newer than A
    When I choose Unique Notification
    Then only B and the unique notice remain visible after entry

  Scenario: Choose a different placement for one notification
    Given Placement lists TopLeft, TopCenter, TopRight, LeftCenter, RightCenter, BottomLeft, BottomCenter and BottomRight
    And I select BottomLeft or TopLeft if the override is BottomLeft
    When I choose a different placement for one notification
    Then that notice appears at its chosen edge and the default placement stays unchanged

  Scenario: Choose System only
    Given the system permits notifications
    When I choose System only
    Then Build finished appears in the system center without an in-app copy
    And the message reads “Delivered straight to the notification center.”

  Scenario: Choose In-app and system
    Given system notifications are enabled
    When I choose In-app and system
    Then both destinations show “Build finished” and “Shown as a toast and in the notification center.”

  Scenario: Choose Dismiss All
    Given a manual notice and an unrelated persistent notice are visible
    When I choose Dismiss All
    Then the manual notice disappears and the unrelated notice stays visible

  Scenario: Repeat Dismiss All
    Given the first Dismiss All removed the manual notice
    And the persistent Click vs Close notice remains alone
    When I choose Dismiss All again
    Then the same Click vs Close notice remains alone

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Show transient feedback without interrupting the current task. |
      | Default | Show a short message. |
      | Types | Use semantic treatments for common outcomes. |
      | Title and description | Pair a concise title with supporting detail. |
      | Unique | Replace duplicate notifications by type. |
      | Keyed | Keep separate unique notifications with keys. |
      | Action | Add an inline action to the notification. |
      | Lifecycle | Handle body clicks and close events independently. |
      | Placement per notification | Override the global placement for a single notification. |
      | System notification | Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity(). |
      | Custom content | Render application-owned notification content. |
      | Manual close | Keep a notification visible until it is dismissed. |

  Scenario: Read Max items
    Given the notification toolbar is visible
    When I read Max items
    Then 1, 2, 3, 5 and 10 appear with only the current limit checked

  Scenario: Show Custom Notification
    Given Custom content is visible
    When I choose Show Custom Notification
    Then “This is a custom notification.” precedes List item 1, List item 2 and Click here
    And Click here targets https://github.com/longbridge/gpui-kit
    And no plain body or type icon appears

  Scenario: Set Max items to 1
    Given the Max items menu is open and only 10 is checked
    When I choose 1 in Max items
    Then the menu closes and the toolbar reads “Max items: 1”
    And Placement remains TopRight

  Scenario: Set Max items to 2
    Given the Max items menu is open and only 10 is checked
    When I choose 2 in Max items
    Then the menu closes and the toolbar reads “Max items: 2”
    And Placement remains TopRight

  Scenario: Set Max items to 3
    Given the Max items menu is open and only 10 is checked
    When I choose 3 in Max items
    Then the menu closes and the toolbar reads “Max items: 3”
    And Placement remains TopRight

  Scenario: Set Max items to 5
    Given the Max items menu is open and only 10 is checked
    When I choose 5 in Max items
    Then the menu closes and the toolbar reads “Max items: 5”
    And Placement remains TopRight

  Scenario: Set Max items to 10
    Given the Max items menu is open and only 1 is checked
    When I choose 10 in Max items
    Then the menu closes and the toolbar reads “Max items: 10”
    And Placement remains TopRight
