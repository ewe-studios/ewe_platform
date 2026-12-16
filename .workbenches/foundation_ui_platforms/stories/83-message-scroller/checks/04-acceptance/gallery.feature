Feature: MessageScroller in the component gallery

  Scenario: Open MessageScroller
    Given I have the component gallery open
    When I open MessageScroller
    Then Conversation reports the follow and scrolled-up states and offers Append, Prepend history and Scroll to unread
    And New Chat, Streaming responses, Loading earlier messages, Jumping to messages and Empty conversation follow
    And Custom jump button and Application-owned controls finish the page
    And the square Send control stays fully inside the chat with equal right and bottom insets

  Scenario: Choose Append
    Given Conversation follows its latest message
    When I choose Append
    Then New message 9 appears once at the bottom and the view follows it

  Scenario: Append while reading history
    Given an earlier message is at the top of the visible area
    When I append while reading history
    Then the same message stays at the same height and the unread marker stays before the original fifth message

  Scenario: Choose Scroll to unread
    Given unread messages exist
    When I choose Scroll to unread
    Then the first unread message becomes visible with its boundary

  Scenario: Choose Prepend history
    Given an earlier message is visible
    When I choose Prepend history
    Then Earlier history 1 through Earlier history 5 precede the original first row at its unchanged height
    And the unread marker stays with the original fifth message
    And repeating after reset with half the first row clipped preserves its offset and the next row

  Scenario: Send a nonempty draft
    Given New Chat shows How can I help you today?
    When I send a nonempty draft
    Then the typed message appears once with its surrounding spaces and the composer clears
    And sending an empty or whitespace-only draft adds no row and preserves the draft

  Scenario: Choose Reset conversation
    Given a conversation has additional messages and the composer contains Draft
    When I choose Reset conversation
    Then the original messages and unread boundary return while Draft stays in the composer
    And New Chat and How can I help you today? remain above the composer

  Scenario: Choose Stream response
    Given the stream is idle
    When I choose Stream response
    Then Preparing response… becomes The after 110 milliseconds and The virtual after another 110 milliseconds
    And Stop works while Stream response and Expand response stay disabled
    And Reset restores seven rows and cancels pending words

  Scenario: Choose Stop
    Given a response is growing
    When I choose Stop
    Then the partial response stays visible and stops growing

  Scenario: Choose Expand response
    Given the last row holds the stopped response The virtual list
    When I choose Expand response
    Then the same response gains height without duplication or a jump away from the current message

  Scenario: Choose Load five earlier
    Given a saved message anchors the list
    When I choose Load five earlier
    Then exactly five older messages precede the previous first message and the anchor stays still

  Scenario: Choose Message 9
    Given I load five earlier rows in Loading earlier messages and choose First message in Jumping to messages
    When I choose Message 9
    Then the ninth entry in Jumping to messages comes into view without moving history or streaming

  Scenario: Choose First message
    Given the middle is visible
    When I choose First message
    Then the first message comes into view

  Scenario: Choose Latest
    Given the first message is visible
    When I choose Latest
    Then the final message comes into view

  Scenario: Choose Add first message
    Given No messages yet is visible
    When I choose Add first message
    Then a single message replaces Send a message to start the conversation and the action becomes Clear conversation

  Scenario: Choose Clear conversation
    Given the first message is visible
    When I choose Clear conversation
    Then both empty-state lines and Add first message return

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A virtualized message list with tail following, unread navigation, and anchor preservation. |
      | Conversation | Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior. |
      | Streaming responses | Append one assistant response, grow its text progressively, and remeasure only that row. |
      | Loading earlier messages | Prepend history without disturbing the currently visible message anchor. |
      | Jumping to messages | Applications resolve stable message IDs to their current row indices. |
      | Empty conversation | The application owns empty states and switches to a virtual list when data arrives. |
      | Custom jump button | Change the built-in button, transition, tooltip, list spacing, and row styles. |
      | Application-owned controls | Disable built-in chrome and place the jump action wherever the product needs it. |

  Scenario: Press its Send icon
    Given the composer contains Draft
    When I press its Send icon
    Then Draft appears once and the composer clears

  Scenario: Activate the down arrow in Streaming responses
    Given a response grows while I read its earlier text
    When I activate the down arrow in Streaming responses
    Then the growing end comes into view and the response follows new text
    And the full-width bottom fade disappears at the end

  Scenario: Choose Scroll to first
    Given Application-owned controls is visible
    When I choose Scroll to first
    Then the earliest entry appears and Jump to latest becomes available without a built-in arrow or scrollbar

  Scenario: Show the custom jump control
    Given Custom jump button reads Hidden at Conversation message 18
    When I choose Reveal jump button
    Then the first message comes into view and Hidden changes to Visible
    And a small outlined Latest button shows a downward arrow

  Scenario: Inspect the custom tooltip
    Given Custom jump button reads Visible
    When I hover over its Latest button
    Then the tooltip reads “Return to the latest message”

  Scenario: Return only the custom list
    Given Custom jump button reads Visible and Application-owned controls shows its first message
    When I choose Latest in Custom jump button
    Then Conversation message 18 appears and Visible changes to Hidden
    And Application-owned controls stays at the first message

  Scenario: Restore the application list
    Given Jump to latest is available beside Scroll to first
    When I choose Jump to latest
    Then Conversation message 18 appears and Jump to latest becomes unavailable
    And the list has no internal jump button or scrollbar

  Scenario: Identify the new oldest message
    Given I loaded five earlier messages once
    When I choose Scroll to oldest
    Then Earlier saved message 1 appears at the top
    And Earlier saved messages 2 through 5 follow in order before the original first message
