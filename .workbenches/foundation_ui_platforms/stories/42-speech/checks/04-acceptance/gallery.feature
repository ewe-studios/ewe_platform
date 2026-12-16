Feature: Speech in the component gallery

  Scenario: Open Speech
    Given I have the component gallery open
    When I open Speech
    Then With a custom recognizer and System recognizer occupy separate examples
    And the empty editable field invites Type or dictate

  Scenario: Start dictation
    Given the custom example contains no text
    When I start dictation
    Then the interim words grow into “Speech input turns what you say into text.” without repeating the partial phrase

  Scenario: Continue listening
    Given the first phrase is complete and the field is empty
    When I continue listening
    Then “Any recognizer plugs in through one trait.” follows the first sentence in the temporary transcript
    And the editable field stays empty until I stop listening

  Scenario: Stop listening
    Given the custom example shows “Speech input” below an empty field
    When I stop listening before the next word
    Then the field contains “Speech input” exactly once and stays editable
    And the partial result and both waveforms disappear
    And no remaining words enter the field

  Scenario: Stop before any words appear
    Given the custom recognizer is listening and the field contains “Plan”
    When I stop listening before any words appear
    Then the field still contains only “Plan”

  Scenario: Try the unavailable system recognizer
    Given system recognition is unavailable and both fields contain different drafts
    When I try the disabled system microphone
    Then neither field changes and no recording starts

  Scenario: Receive a recognition error
    Given the custom example is listening and the field contains “Plan”
    When the recognizer reports “Microphone unavailable”
    Then an error notification reads “speech recognition failed: Microphone unavailable”
    And the draft still reads “Plan”

  Scenario: Dictate a short phrase
    Given the permitted system recognizer is listening beside the custom draft “Plan”
    When I finish dictating “Add notes”
    Then the system field reads “Add notes” and the custom field still reads “Plan”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Dictate text through the system recognizer or your own. |
      | With a custom recognizer | A recognizer defined in this story types a scripted sentence while it receives audio. |
      | System recognizer | Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled. |

  Scenario: Read the partial result before the sentence finishes
    Given the custom recognizer is listening
    When I read the partial result before the sentence finishes
    Then words appear below the field with a large waveform and the draft keeps its prior content
    And a smaller waveform appears next to the stop button

  Scenario: Inspect the final transcript
    Given the first sentence appears below an empty field
    When I stop listening before the second sentence starts
    Then the field reads “Speech input turns what you say into text.”
    And the temporary transcript disappears
