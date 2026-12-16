Feature: Notification in the component gallery

  Scenario: Open Notification
    Given I have the component gallery open
    When I open Notification
    Then Placement and Max items precede Default, Types, Title and description, Unique, Keyed, Action and Lifecycle
    And per-message placement, system delivery, custom content and manual close follow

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

  Scenario: Read the four headings
    Given the title examples are visible
    When I read the four headings
    Then All changes saved, Payment received, Connection unstable and Request failed each retain their own supporting text

  Scenario: Show the same unique notification again
    Given a unique notification is visible
    When I show the same unique notification again
    Then only one notice of that type remains

  Scenario: Show B Notification
    Given an A notification is visible
    When I show B Notification
    Then both notices remain with distinct A and B messages

  Scenario: Show A again
    Given both keyed notices are visible
    When I show A again
    Then only the A notice is replaced

  Scenario: Choose Retry
    Given the request error shows Retry
    When I choose Retry
    Then the notification disappears without a visible retry result

  Scenario: Click its body
    Given Click vs Close is open
    When I click its body
    Then no new on-screen action report appears

  Scenario: Use its close button
    Given Click vs Close is open
    When I use its close button
    Then the notification disappears without an on-screen action report

  Scenario: Show another distinct notice
    Given the stack has reached its selected maximum
    When I show another distinct notice
    Then the stack does not exceed its selected limit

  Scenario: Choose a different placement for one notification
    Given the default placement is set
    When I choose a different placement for one notification
    Then that notice appears at its chosen edge and the default placement stays unchanged

  Scenario: Choose System only
    Given the system permits notifications
    When I choose System only
    Then Build finished appears in the system center without an in-app copy

  Scenario: Choose In-app and system
    Given system notifications are enabled
    When I choose In-app and system
    Then both destinations show the notice

  Scenario: Choose Dismiss All
    Given a manual notice and an unrelated persistent notice are visible
    When I choose Dismiss All
    Then the manual notice disappears and the unrelated notice stays visible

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
