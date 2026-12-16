Feature: Textarea in the component gallery

  Scenario: Open Textarea
    Given I have the component gallery open
    When I open Textarea
    Then the editable field contains the multilingual greeting above Insert Text and Replace Text
    And the caret position sits at the right end of the button row
    And No Wrap, Auto Grow, Spell Check and Auto Grow with No Wrap follow
    And the remaining examples show Submit on Enter, Paste Images and Atomic inline tokens

  Scenario: Choose Insert Text
    Given the caret separates A and B
    When I choose Insert Text
    Then the value reads AHello 你好B and the position follows the inserted characters

  Scenario: Choose Replace Text
    Given the text contains a previous draft
    When I choose Replace Text
    Then only Hello 你好 remains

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
    Then the spelling suggestions relate to Teh and the other words stay unchanged

  Scenario: Insert a line break
    Given Auto Grow with No Wrap contains one long line
    When I insert a line break
    Then the field grows for the new line and long content remains horizontally scrollable

  Scenario: Press Shift and Enter
    Given the chat draft reads One
    When I press Shift and Enter
    Then a new line starts and the draft has not been sent

  Scenario: Press Enter
    Given the chat draft contains two lines
    When I press Enter
    Then the two lines submit once and the chat field clears

  Scenario: Paste a screenshot
    Given the composer contains text
    When I paste a screenshot
    Then an image attachment appears above the composer with a distinct filename and byte count
    And the message text stays intact

  Scenario: Delete the token
    Given an inline token follows a word
    When I delete the token
    Then the entire token disappears without removing the preceding word

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Input with multi-line mode. |
      | Paste Images (Composer) | Paste a screenshot, it lands as an attachment pill above. |
      | Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |

  Scenario: Paste an image into that draft
    Given the composer has a draft
    When I paste an image into that draft
    Then its filename and byte count appear above the field with the draft intact
