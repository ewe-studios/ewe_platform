Feature: Questionnaire in the component gallery

  Background:
    Given I open a fresh English example in each mode, Local and signed Server

  Scenario: Open Questionnaire
    Given I have the component gallery open
    When I open Questionnaire
    Then Complete flow asks What should we prototype next?
    And Delegation starts selected ahead of Question prompts and Both together
    And the Another direction field shows “Type another direction…”
    And Both together has no supporting text
    And the navigation area reports current item and available actions

  Scenario: Try to finish without a handle
    Given the required Public handle is empty
    When I press Next in Internal validation
    Then Choose a public handle stays current with “Choose an answer to continue.”

  Scenario: Choose Question prompts
    Given Delegation is selected
    When I choose Question prompts
    Then the flow advances to tools

  Scenario: Return to the saved direction
    Given Question prompts advanced Complete flow to tools
    When I choose Previous
    Then only Question prompts is selected

  Scenario: Continue to tools
    Given the first question has an answer
    When I choose Next
    Then Which tools do you use? offers Editor, Terminal, disabled Browser and Another tool

  Scenario: Add Terminal
    Given Editor is selected
    When I add Terminal
    Then Editor and Terminal show Check marks and Browser has no mark
    And Another tool still contains Terminal

  Scenario: Try to select Browser
    Given the tools question is open
    When I try to select Browser
    Then Browser stays unavailable and current answers remain unchanged

  Scenario: Choose Skip
    Given the optional tone question shows Direct and Warm
    When I choose Skip
    Then tone has status Skipped and the flow submits without advanced
    And tone has no answer

  Scenario: Choose Previous
    Given a previous answer exists
    When I choose Previous
    Then the preceding enabled question returns with its saved answer

  Scenario: Submit the short handle
    Given the public handle contains ab
    When I press Next in Internal validation
    Then Use at least three characters. appears without completing the flow

  Scenario: Apply server error
    Given I cleared the initial workspace error and chose Personal
    When I apply server error
    Then This workspace is not available. appears and the answer stays intact

  Scenario: Choose Clear error
    Given Personal is selected and I applied the server error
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
    Then Confirm the keyboard result offers Keep it and Change it

  Scenario: Return to the saved letter choice
    Given B advanced Letters to Confirm the keyboard result
    When I choose Previous
    Then only Second choice is selected in Letters

  Scenario: Type ABC
    Given the custom text field has focus
    When I type ABC
    Then the field reads ABC and the three letter shortcuts do not run

  Scenario: Press Right outside the text field
    Given the unanswered Letters group has focus outside the input and radio choices
    When I press Right outside the text field
    Then Question 1 of 2 stays active with no selected choice or draft
    And focus stays on Letters and no validation error appears

  Scenario: Reject Enter with an empty answer
    Given the focused Letters input is empty on Question 1 of 2
    When I press Enter
    Then Question 1 of 2 stays active with no selected choice or draft
    And no validation error appears

  Scenario: Press Enter
    Given the focused Letters input contains abc on Question 1 of 2
    When I press Enter
    Then Confirm the keyboard result shows Question 2 of 2 with Keep it and Change it

  Scenario: Choose Jump to runtime question
    Given the controlled example shows Delivery
    When I choose Jump to runtime question
    Then Runtime becomes current

  Scenario: Choose Cloud
    Given Runtime is open
    When I choose Cloud
    Then Delivery becomes question 2 of 3

  Scenario: Skip Delivery on the Cloud path
    Given Delivery is question 2 of 3 after I chose Cloud
    When I choose Not now
    Then Environment offers Staging and Production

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
    Given Personal has the workspace error and Complete flow has Question prompts selected
    When I press “Fix and submit again”
    Then Team becomes selected and the external error clears before the corrected submission
    And Question prompts stays selected in Complete flow

  Scenario: Choose Compact
    Given the custom composition is visible
    When I choose Compact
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

  Scenario Outline: Resize from <start> to <size> with an existing answer
    Given Complete flow shows question 2 of 3 with only Editor checked
    And Another tool contains Terminal without a Terminal check mark
    And the open Size menu shows <start> after <history>
    When I choose <size> from Size
    Then the toolbar shows “Size: <size>” with the menu closed
    And question 2 of 3 keeps the original answer summary
    And Editor alone stays checked and Browser stays disabled
    And Another tool still contains Terminal
    And the tools and handle fields keep their widths of 448 and 600 logical pixels
    And both field heights measure <height> logical pixels
    And the Editor badge measures <badge> logical pixels per side
    And the gap between Editor and Terminal measures <gap> logical pixels

    Examples:
      | start  | size   | history                                           | height | badge | gap |
      | Medium | XSmall | selecting Editor                                  | 20     | 16    | 4   |
      | XSmall | Small  | choosing XSmall                                   | 24     | 18    | 6   |
      | Small  | Medium | choosing XSmall then Small                        | 32     | 20    | 8   |
      | Medium | Large  | choosing XSmall then Small then Medium            | 44     | 24    | 10  |
      | Large  | Medium | choosing XSmall then Small then Medium then Large | 32     | 20    | 8   |
