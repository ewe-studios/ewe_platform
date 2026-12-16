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
    Given the first phrase is complete
    When I continue listening
    Then “Any recognizer plugs in through one trait.” follows once and the first sentence remains

  Scenario: Stop listening
    Given dictation is active
    When I stop listening
    Then new words stop appearing and the text remains editable

  Scenario: Dictate a short phrase
    Given the system recognizer is available and permitted
    When I dictate a short phrase
    Then the recognized phrase appears only in its own field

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
    Given the first phrase has finished
    When I inspect the final transcript
    Then the complete first sentence appears once in the field without duplicate partial words
