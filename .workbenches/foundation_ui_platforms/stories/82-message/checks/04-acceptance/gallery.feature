Feature: Message in the component gallery

  Scenario: Open Message
    Given I have the component gallery open
    When I open Message
    Then Alice at 10:24 AM asks Can you review this? with Read on the incoming side
    And You at 10:25 AM answers Sure — I will send notes shortly. with Delivered on the outgoing side

  Scenario: Compare the sender slots
    Given Avatar is visible
    When I compare the sender slots
    Then Alice Chen has a portrait, Jordan Park has initials and the empty slot keeps the grouped text aligned

  Scenario: Read the support message
    Given Header and footer is visible
    When I read the support message
    Then Support team carries Support and 10:42 AM above the assignment text
    And Read by 3 people follows that text and You · Just now precedes the reply

  Scenario: Navigate through its actions by keyboard
    Given the install failure is visible
    When I navigate through its actions by keyboard
    Then Copy message, Like message and Save message each have their own focus target

  Scenario: Inspect its footer
    Given the response could not be sent
    When I inspect its footer
    Then Failed to send and Retry belong to that response only

  Scenario: Read the two messages
    Given the attachment example is visible
    When I read the two messages
    Then the cover question includes an image and the reply contains sales-dashboard.pdf, PDF · 2.4 MB and Open

  Scenario: Read the assistant response
    Given Multiple bubbles is visible
    When I read the assistant response
    Then Assistant and Just now precede the review, the thumbs-up count reads 2 and Response complete closes the group

  Scenario: Read Group and Custom style
    Given the grouped draft is visible
    When I read Group and Custom style
    Then I attached the draft. precedes The second page needs attention.
    And System identifies the archive notice and No further action required stays on its own ghost surface

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Compose sender identity, metadata, rich content, and message actions. |
      | Alignment | The message owns alignment for all of its named slots. |
      | Avatar | Use sender avatars, initials, or an empty slot to preserve alignment. |
      | Header and footer | Compose sender metadata, timestamps, and delivery status explicitly. |
      | Actions | Keep copy, feedback, and retry actions keyboard-accessible. |
      | Attachment | Mix image previews, file attachments, and text within one message. |
      | Multiple bubbles | A message can hold multiple surfaces, reactions, and long-form text. |
      | Group | Group consecutive messages while keeping each row composable. |
      | Custom style | Every structural part accepts GPUI style refinements. |
      | Ghost surface | Typed ghost bubbles automatically remove metadata insets. |

  Scenario: Activate its Retry action
    Given the Actions sample reads Failed to send
    When I activate its Retry action
    Then the same response remains without a network result or new message
    And the image and report under Attachment stay separate
