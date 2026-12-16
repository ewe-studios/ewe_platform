Feature: Message in the component gallery

  Background:
    Given I start a fresh Local or signed Server gallery in English

  Scenario: Open Message
    Given I have the component gallery open
    When I open Message
    Then Alice at 10:24 AM asks Can you review this? with Read on the incoming side
    And You at 10:25 AM answers Sure — I will send notes shortly. with Delivered on the outgoing side

  Scenario: Compare the sender slots
    Given Avatar is visible
    When I compare the sender slots
    Then Alice Chen uses a portrait source and Jordan Park shows JP
    And the transparent third slot keeps all three bubbles aligned

  Scenario: Read the support message
    Given Header and footer is visible
    When I read the support message
    Then ST sits beside “Your issue has been assigned to the team.” under Support · 10:42 AM
    And Read by 3 people follows that text and You · Just now precedes the reply

  Scenario Outline: Tab from <source> to <target>
    Given Actions shows “The install failure is coming from the workspace package.”
    And Copy, Heart and Star appear in order below that message
    And the separate failed response shows Failed to send beside Retry
    And only <source> has keyboard focus
    When I press Tab once
    Then <source> loses its focus ring
    And only <target> has focus on <control> under <owner>
    And neither message changes and no button activates

    Examples:
      | source       | target       | control     | owner               |
      | Copy message | Like message | Heart       | the install message |
      | Like message | Save message | Star        | the install message |
      | Save message | Retry        | Retry text  | the failed response |

  Scenario Outline: Press Enter on <action>
    Given Actions shows the install message above the failed response
    And <action> has focus on <icon> under the install message
    And the clipboard contains “Private note”
    When I press Enter once
    Then the clipboard still contains “Private note”
    And Copy, Heart and Star keep their original appearance and order
    And the install message remains above the failed response with Failed to send and Retry

    Examples:
      | action       | icon  |
      | Copy message | Copy  |
      | Like message | Heart |
      | Save message | Star  |

  Scenario: Inspect its footer
    Given the response could not be sent
    When I inspect its footer
    Then Failed to send and Retry belong to that response only
    And no draft editor or file retry appears

  Scenario: Read the two messages
    Given the attachment example is visible
    When I read the two messages
    Then the image sits above “Can you use this image on the cover?” on the right
    And the left reply reads “Done. Here is the updated report.”
    And Alice’s avatar shows AL beside the file row
    And a document icon precedes the sales-dashboard.pdf title above “PDF · 2.4 MB”
    And the 1141 by 1399 light view shortens the title after “sales-dashboa” with an ellipsis
    And Open follows the file details without covering them

  Scenario: Press Enter on Open
    Given Open has focus beside sales-dashboard.pdf in the Attachment reply
    And the image preview belongs to the cover question
    When I press Enter once
    Then Open sends no link request
    And the preview remains separate from sales-dashboard.pdf with PDF · 2.4 MB and Open

  Scenario: Read the assistant response
    Given Multiple bubbles is visible
    When I read the assistant response
    Then Assistant and Just now precede the review, the thumbs-up count reads 2 and Response complete closes the group

  Scenario: Press Enter on Like this response
    Given the second assistant bubble shows 👍 2 with focus on Like this response
    And the first assistant bubble has no reaction
    When I press Enter once
    Then the second bubble still shows 👍 2
    And the first bubble has no reaction and Response complete remains below the pair

  Scenario: Read Group and Custom style
    Given the grouped draft is visible
    When I read Group and Custom style
    Then I attached the draft. precedes The second page needs attention.
    And System precedes The conversation has been archived. and Just now follows it on the padded surface
    And Ghost surface places System and Just now above the same notice with No further action required below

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
    And Retry has focus below “The response could not be sent.”
    And Attachment shows the cover preview and sales-dashboard.pdf
    When I press Enter once
    Then Failed to send and Retry remain below that response
    And the same response remains without a network result or new message
    And the image and report under Attachment stay separate
