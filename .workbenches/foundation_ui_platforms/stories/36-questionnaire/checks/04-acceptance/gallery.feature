Feature: Questionnaire in the component gallery

  Scenario: Open Questionnaire
    Given I have the component gallery open
    When I open Questionnaire
    Then Complete flow asks What should we prototype next?
    And Delegation starts selected ahead of Question prompts, Both together and Another direction
    And Both together has no supporting text
    And the navigation area reports current item and available actions

  Scenario: Try to finish without a handle
    Given the required Public handle is empty
    When I try to finish the flow
    Then the question stays current with validation feedback

  Scenario: Choose Question prompts
    Given Delegation is selected
    When I choose Question prompts
    Then only Question prompts stays selected

  Scenario: Continue to tools
    Given the first question has an answer
    When I choose Next
    Then Which tools do you use? offers Editor, Terminal, disabled Browser and Another tool

  Scenario: Add Terminal
    Given Editor is selected
    When I add Terminal
    Then both selections stay visible

  Scenario: Try to select Browser
    Given the tools question is open
    When I try to select Browser
    Then Browser stays unavailable and current answers remain unchanged

  Scenario: Choose Skip
    Given the optional tone question shows Direct and Warm
    When I choose Skip
    Then the flow skips tone and the disabled advanced question without creating an answer

  Scenario: Choose Previous
    Given a previous answer exists
    When I choose Previous
    Then the preceding enabled question returns with its saved answer

  Scenario: Submit the short handle
    Given the public handle contains ab
    When I submit the short handle
    Then Use at least three characters. appears without completing the flow

  Scenario: Apply server error
    Given the external error example has a valid draft
    When I apply server error
    Then This workspace is not available. appears and the answer stays intact

  Scenario: Choose Clear error
    Given the server error is visible
    When I choose Clear error
    Then the external error disappears without clearing the answer

  Scenario: Choose Reset complete flow
    Given the completed flow has saved answers
    When I choose Reset complete flow
    Then the first item returns with Delegation selected and completion false
    And Another tool has its original Terminal draft

  Scenario: Press B
    Given the letter shortcuts have focus outside text
    When I press B
    Then Second choice becomes selected

  Scenario: Type ABC
    Given the custom text field has focus
    When I type ABC
    Then the field reads ABC and the three letter shortcuts do not run

  Scenario: Press Right outside the text field
    Given the keyboard question has no answer
    When I press Right outside the text field
    Then the current question stays active

  Scenario: Press Enter
    Given the active question has a valid answer
    When I press Enter
    Then the next enabled question becomes current

  Scenario: Choose Jump to runtime question
    Given the controlled example is visible
    When I choose Jump to runtime question
    Then Runtime becomes current

  Scenario: Choose Cloud
    Given Runtime is open
    When I choose Cloud
    Then Environment becomes available

  Scenario: Choose Open Questionnaire Dialog
    Given the dialog example is visible
    When I choose Open Questionnaire Dialog
    Then Workspace setup opens with Cancel and the question content

  Scenario: Choose Cancel
    Given Workspace setup is open
    When I choose Cancel
    Then the dialog closes without submitting a result

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Composable multi-step questions with answers, validation, progress, and navigation. |
      | Complete flow | Required single choice, multiple choice, freeform input, skip, disabled item, and submit events. |
      | Validation and external errors | Next validates the active item; external errors remain host-owned until cleared or fixed. |
      | Navigation state | The host can inspect current item, answers, status, available actions, and events. |
      | Shortcuts and keyboard | The fixture exposes focus, answers, drafts, and events while testing the full keyboard contract. |
      | Controlled current, conditional items, and custom actions | The host synchronizes Environment from the Runtime answer; custom actions use NavigationState visibility. |
      | Card and Dialog composition | GroupBox or Dialog owns the surface and its close behavior; the questionnaire keeps progress, items, and actions together. |
      | Custom choice composition | Customize indicator, content, shortcut renderers, and style seams while preserving Questionnaire state and behavior. |

  Scenario: Choose Fix and submit again
    Given the separate external example shows a server error
    When I choose Fix and submit again
    Then Team becomes selected and the external error clears before the corrected submission
    And the complete flow retains its own answers

  Scenario: Choose Compact there
    Given the custom composition is visible
    When I choose Compact there
    Then Compact gains the selection mark without affecting the other questionnaire

  Scenario: Inspect the custom navigation
    Given the controlled example is open
    When I compare the available actions across questions
    Then Back, Not now, Continue and Finish belong to the custom example

  Scenario: Compare letter and number shortcuts
    Given the first questions in Letters and Numbers are visible
    When I compare the two sets of shortcuts
    Then Letters asks “Choose an answer or type your own”
    And Numbers asks “Choose an answer with a number”
    And both show these choices in order
      | Choice | Letters | Numbers |
      | First choice | A | 1 |
      | Second choice | B | 2 |
      | Third choice | C | 3 |
    And only Letters has the field “Type without triggering A, B, or C…”

  Scenario: Select the third numbered answer
    Given Second choice is selected in Letters and Numbers has focus
    When I press 3
    Then Third choice becomes selected in Numbers and Second choice stays selected in Letters
