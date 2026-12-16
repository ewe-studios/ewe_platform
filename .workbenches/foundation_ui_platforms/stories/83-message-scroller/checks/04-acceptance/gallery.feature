Feature: MessageScroller in the component gallery

  Scenario: Open MessageScroller
    Given I have the component gallery open
    When I open MessageScroller
    Then Conversation reports the follow and scrolled-up states and offers Append, Prepend history and Scroll to unread
    And New Chat, Streaming responses, Loading earlier messages, Jumping to messages and Empty conversation follow

  Scenario: Choose Append
    Given Conversation follows its latest message
    When I choose Append
    Then one new numbered message appears at the bottom and the view follows it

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
    Then older messages appear without moving the current reading position
    And the unread marker stays with the original fifth message

  Scenario: Send a nonempty draft
    Given New Chat shows How can I help you today?
    When I send a nonempty draft
    Then the typed message appears once and the composer clears

  Scenario: Choose Reset conversation
    Given a conversation has additional messages and the composer contains Draft
    When I choose Reset conversation
    Then the original messages and unread boundary return while Draft stays in the composer
    And New Chat and How can I help you today? remain above the composer

  Scenario: Choose Stream response
    Given the stream is idle
    When I choose Stream response
    Then Preparing response… grows into one assistant message and the status changes to Streaming

  Scenario: Choose Stop
    Given a response is growing
    When I choose Stop
    Then the partial response stays visible and stops growing

  Scenario: Choose Expand response
    Given a response is visible above the last row
    When I choose Expand response
    Then the same response gains height without duplication or a jump away from the current message

  Scenario: Choose Load five earlier
    Given a saved message anchors the list
    When I choose Load five earlier
    Then exactly five older messages precede the previous first message and the anchor stays still

  Scenario: Choose Scroll to oldest
    Given older messages have loaded
    When I choose Scroll to oldest
    Then the earliest saved message appears at the top

  Scenario: Choose Message 9
    Given new history precedes the original conversation
    When I choose Message 9
    Then the ninth entry in Jumping to messages comes into view without changing the history example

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

  Scenario: Choose Reveal jump button
    Given the custom example follows the tail
    When I choose Reveal jump button
    Then the small outlined Latest action appears

  Scenario: Choose Jump to latest
    Given the application controls show the first message
    When I choose Jump to latest
    Then the last message appears without moving the other examples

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

  Scenario: Choose Scroll to first
    Given Application-owned controls is visible
    When I choose Scroll to first
    Then the earliest entry appears and Jump to latest becomes available without a built-in arrow
