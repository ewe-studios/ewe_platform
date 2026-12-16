Feature: Textarea in the component gallery

  Scenario: Open Textarea
    Given I have the component gallery open
    When I open Textarea
    Then the editable field contains the multilingual greeting above Insert Text and Replace Text
    And the caret position sits at the right end of the button row
    And No Wrap, Auto Grow, Spell Check and Auto Grow with No Wrap follow
    And the remaining examples show Submit on Enter, Paste Images and Atomic inline tokens

  Scenario: Choose Insert Text
    Given the caret separates a and b
    When I choose Insert Text
    Then the value reads aHello 你好b and the position reads 0:9

  Scenario: Choose Replace Text
    Given I select the entire previous draft
    When I choose Replace Text
    Then only Hello 你好 remains and the position reads 0:8

  Scenario: Narrow the field
    Given No Wrap has a long line
    When I narrow the field
    Then the line scrolls horizontally without a new line break

  Scenario: Enter a second line
    Given Auto Grow contains one line
    When I enter a second line
    Then the field grows and both lines remain visible

  Scenario: Right-click that word
    Given the first word in Spell Check reads Teh
    When I right-click that word
    Then the only spelling guess is “the” and the other words stay unchanged

  Scenario: Insert a line break
    Given Auto Grow with No Wrap contains one long line
    When I insert a line break
    Then the field grows for the new line and long content remains horizontally scrollable

  Scenario: Press Shift and Enter
    Given the chat draft reads one
    When I press Shift and Enter
    Then a new line starts and the draft has not been sent

  Scenario: Press Enter
    Given the chat draft contains “ one” and “two ” on separate lines
    When I press Enter
    Then one message contains “one” and “two” on separate lines and the chat field clears

  Scenario: Paste a screenshot
    Given the composer contains text
    When I paste a screenshot
    Then pasted-image-0.png appears above the composer with FileText, the image format, byte count and Close
    And the message text stays intact

  Scenario: Delete the token
    Given I select @alice after “ask ” in the original text
    When I delete the token
    Then “ask  to review” remains and the image range becomes 55..64 and the skill range becomes 73..82

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Input with multi-line mode. |
      | Paste Images (Composer) | Paste a screenshot, it lands as an attachment pill above. |
      | Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |

  Scenario: Remove the first of two pasted images
    Given the composer holds a draft and pasted-image-0.png and pasted-image-1.png
    When I choose Close on pasted-image-0.png
    Then only pasted-image-1.png remains above the unchanged draft with its original byte count

  Scenario: Read both empty message fields
    Given the chat and composer drafts are empty
    When I read their prompts
    Then Submit on Enter shows “Type a message, Enter to send, Shift+Enter for newline”
    And Paste Images shows “Paste a screenshot here, it becomes an attachment above”

  Scenario: Save the initial token draft
    Given the initial draft contains /commit-pr, @alice, [Image 1] and $gpui-kit
    When I choose Save draft
    Then Status reads Draft saved and all four tokens remain

  Scenario: Remove a saved reference
    Given the original draft is saved and the entire @alice token is selected
    When I press Delete
    Then Text loses @alice, References loses person:alice and Tokens loses Alice
    And the other three tokens remain

  Scenario: Restore the saved token draft
    Given the saved initial draft has four tokens and the editor no longer contains @alice
    When I choose Restore draft
    Then Status reads Draft restored and Text regains @alice between “ask” and “to review”
    And References lists command:commit-pr 0..10, person:alice 44..50, image:1 61..70, skill:gpui-kit 79..88
    And Tokens shows /commit-pr, Alice, Image 1 and gpui-kit in that order

  Scenario: Send the original token draft
    Given Atomic inline tokens contains the initial draft
    When I choose Send in Atomic inline tokens
    Then Status shows Sent followed by the quoted draft with an escaped newline and “with 4 references”
    And the draft and four ranges remain unchanged

  Scenario: Prevent restoration with Readonly
    Given the draft is editable and Restore draft is available
    When I check Readonly
    Then Restore draft becomes unavailable and the current draft stays unchanged

  Scenario: Prevent restoration with Disabled
    Given the draft is editable and Restore draft is available
    When I check Disabled
    Then Restore draft becomes unavailable and the current draft stays unchanged
