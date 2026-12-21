# Questionnaire · Gallery story

## Context

The Kit registers [QuestionnaireStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L120) for Questionnaire. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Questionnaire

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/questionnaire_story.rs`.

Page title — **Questionnaire**

Page description — “Composable multi-step questions with answers, validation, progress, and navigation.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Complete flow | Required single choice, multiple choice, freeform input, skip, disabled item, and submit events. |
| Validation and external errors | Next validates the active item; external errors remain host-owned until cleared or fixed. |
| Navigation state | The host can inspect current item, answers, status, available actions, and events. |
| Shortcuts and keyboard | The fixture exposes focus, answers, drafts, and events while testing the full keyboard contract. |
| Controlled current, conditional items, and custom actions | The host synchronizes Environment from the Runtime answer; custom actions use NavigationState visibility. |
| Card and Dialog composition | GroupBox or Dialog owns the surface and its close behavior; the questionnaire keeps progress, items, and actions together. |
| Custom choice composition | Customize indicator, content, shortcut renderers, and style seams while preserving Questionnaire state and behavior. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/54-questionnaire.jpg](../../../design/explorer-review/reference/light/54-questionnaire.jpg) | 1141 × 1399 | 243, 674, 766 |
| [light/54-questionnaire-page2.jpg](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) | 1141 × 1399 | 151, 398, 490, 1112, 1204 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 54-questionnaire](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Questionnaire | 272 | 61 | 151 | 20 |
| Composable multi-step questions with answers, validation, progress, and navigation. | 272 | 100 | 610 | 15 |
| Complete flow | 272 | 196 | 103 | 15 |
| Required single choice, multiple choice, freeform input, skip, disabled item, and submit events. | 272 | 219 | 530 | 11 |
| What should we prototype next? | 475 | 299 | 258 | 17 |
| Choose one direction or write your own. | 475 | 340 | 255 | 13 |
| Question prompts | 514 | 464 | 129 | 16 |
| Show choices while the interface waits. | 514 | 489 | 248 | 11 |
| Type another direction... | 488 | 588 | 155 | 14 |
| Validation and external errors | 272 | 719 | 210 | 12 |
| Next validates the active item; external errors remain host-owned until cleared or fixed. | 272 | 742 | 486 | 11 |
| Internal validation | 635 | 789 | 126 | 13 |
| Choose a public handle | 399 | 860 | 186 | 25 |
| The validator rejects short handles. | 399 | 905 | 222 | 13 |
| External error lifecycle | 618 | 1039 | 160 | 16 |
| Which workspace should we connect? | 399 | 1114 | 306 | 17 |
| Personal | 438 | 1183 | 61 | 13 |
| Team | 437 | 1238 | 39 | 12 |
| This workspace is not available. | 399 | 1295 | 198 | 13 |

[Light · 54-questionnaire-page2](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Questionnaire | 272 | 61 | 151 | 20 |
| Composable multi-step questions with answers, validation, progress, and navigation. | 272 | 99 | 610 | 16 |
| Reset complete flow | 633 | 178 | 130 | 14 |
| Shortcuts and keyboard | 272 | 443 | 171 | 15 |
| Up/Down: move through choices and the freeform input; text editing keeps native arrow | 415 | 513 | 563 | 14 |
| behavior. | 670 | 536 | 54 | 11 |
| Left/Right: switch items outside text input and radio focus; Right requires an answer. | 428 | 563 | 540 | 14 |
| Enter: confirm a filled answer. Command/Ctrl+Enter: confirm the current item. | 450 | 583 | 493 | 28 |
| and are not intercepted. | 621 | 640 | 150 | 13 |
| Letters | 399 | 680 | 49 | 12 |
| Numbers | 862 | 709 | 65 | 13 |
| Choose an answer or type your own | 399 | 746 | 285 | 18 |
| Use Up/Down to include the freeform input in the answer focus order. | 399 | 787 | 442 | 13 |
| First choice | 438 | 835 | 83 | 13 |
| First choice | 901 | 845 | 83 | 13 |
| Second choice | 438 | 889 | 106 | 13 |
| Second choice | 901 | 899 | 106 | 13 |
| Third choice | 437 | 943 | 90 | 13 |
| Third choice | 900 | 953 | 90 | 13 |
| Type without triggering A, B, or C... | 412 | 991 | 224 | 14 |
| Next | 806 | 1040 | 28 | 10 |
| Controlled current, conditional items, and custom actions | 272 | 1157 | 413 | 15 |
| Jump to runtime question | 474 | 1231 | 165 | 14 |
| Environment disabled: choose Cloud on Runtime | 660 | 1232 | 272 | 9 |
| Where will this workflow run? | 399 | 1308 | 232 | 14 |
| Selecting Cloud enables the Environment question. | 399 | 1349 | 327 | 14 |

</details>

### Type a custom answer without firing shortcuts

The three choices read First choice, Second choice and Third choice. Up and Down include the freeform answer in the focus order.

[See the scenarios for Custom answer input takes priority over questionnaire shortcuts](#scenario-reference-1).

### Read the independent questionnaires

Navigation state places Reset complete flow above the current question, status, navigation, answers and event history.
The initial summary reads “Current: direction · enabled items: 3 · complete: false”.

Card and Dialog composition and Custom choice composition each use at most 600 points of width.
The outlined Workspace access card asks “Who can use this workspace?” with Team members before Everyone.
The next question asks “Send setup updates?” with Yes before No.
Open Questionnaire Dialog sits below the card. It opens Workspace setup with Cancel in the footer.
The dialog asks “Which workspace should we open?” with Personal before Team.
The second step asks “How should we verify the setup?” with Targeted checks before Full verification.
Both steps require an answer.

Choose a presentation lists Compact before Comfortable. Compact has an outlined shortcut and a circular indicator.
The circle changes from the muted color to the primary color on selection.
“A custom indicator and composed description.” sits below Compact.
Comfortable uses 65 percent opacity for its indicator and shortcut.

### Pointer and keyboard behavior

Up and Down move among answers. In a text field with content, leave editing keys to the field.
Left and Right change a focused radio choice. Outside that group, Left goes back and Right advances only when the answer permits it.

### Open Questionnaire from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

The desktop sidebar places **Questionnaire** at position 54, counting Introduction as the first page.
Searching for `questionnaire` leaves only **Questionnaire**. Keep the heading and status name equal to the selected row.

### Show the choice before advancing

A changed single choice remains visible for 150 milliseconds before confirmation. Choosing the same answer again confirms it immediately.
Multiple choice stays on the current question. Reduced motion removes the timed hold.
If the user changes questions during the hold, the earlier choice cannot advance the new question.

Kit sources under `crates` — `base/src/questionnaire/state.rs`.

### Live Kit observation on Mac

The initial page exposes Submit. The window does not expose the individual question choices as separate named controls.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Previous action | Back |
| Deferral action | Not now |
| Next action | Continue |
| Final action | Finish |
| Questionnaire title | Workspace access |
| Compact indicator | Compact |
| Compact description | A custom indicator and composed description. |
| Dialog trigger | Open Questionnaire Dialog |
| Dialog heading | Workspace setup |
| Dialog description | Questionnaire validates the answer; the Dialog host owns close and cancel. |
| Dialog dismissal | Cancel |
| Validation and external errors, apply | Apply server error |
| Validation and external errors, clear | Clear error |
| Shortcuts and keyboard, navigation | Up/Down: move through choices and the freeform input; text editing keeps native arrow behavior. |
| Shortcuts and keyboard, activation | A–Z or 1–9: activate enabled choices. While input is focused, typed characters edit the draft and are not intercepted. |

### Kit window at 1600 × 1200

[See the scenarios for Setup opens over the current access card](#scenario-reference-2).

![Navigation state includes the reset control and the event history.](../../../design/explorer-review/reference/states/kit-questionnaire-nav.png)

![Card and Dialog composition precedes Custom choice composition.](../../../design/explorer-review/reference/states/kit-questionnaire-end.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Questionnaire in the component gallery

  Background:
    Given I open a fresh English example in each mode, Local and signed Server

  Rule: Complete flow asks What should we prototype next?

    Scenario: Open Questionnaire
      Given I have the component gallery open
      When I open Questionnaire
      Then Complete flow asks What should we prototype next?
      And Delegation starts selected ahead of Question prompts and Both together
      And the Another direction field shows “Type another direction…”
      And Both together has no supporting text
      And the navigation area reports current item and available actions

  Rule: Choose a public handle stays current with “Choose an answer to continue.”

    Scenario: Try to finish without a handle
      Given the required Public handle is empty
      When I press Next in Internal validation
      Then Choose a public handle stays current with “Choose an answer to continue.”

  Rule: The flow advances to tools

    Scenario: Choose Question prompts
      Given Delegation is selected
      When I choose Question prompts
      Then the flow advances to tools

  Rule: Only Question prompts is selected

    Scenario: Return to the saved direction
      Given Question prompts advanced Complete flow to tools
      When I choose Previous
      Then only Question prompts is selected

  Rule: Which tools do you use? offers Editor, Terminal, disabled Browser and Another tool

    Scenario: Continue to tools
      Given the first question has an answer
      When I choose Next
      Then Which tools do you use? offers Editor, Terminal, disabled Browser and Another tool

  Rule: Editor and Terminal show Check marks and Browser has no mark

    Scenario: Add Terminal
      Given Editor is selected
      When I add Terminal
      Then Editor and Terminal show Check marks and Browser has no mark
      And Another tool still contains Terminal

  Rule: Browser stays unavailable and current answers remain unchanged

    Scenario: Try to select Browser
      Given the tools question is open
      When I try to select Browser
      Then Browser stays unavailable and current answers remain unchanged

  Rule: Tone has status Skipped and the flow submits without advanced

    Scenario: Choose Skip
      Given the optional tone question shows Direct and Warm
      When I choose Skip
      Then tone has status Skipped and the flow submits without advanced
      And tone has no answer

  Rule: The preceding enabled question returns with its saved answer

    Scenario: Choose Previous
      Given a previous answer exists
      When I choose Previous
      Then the preceding enabled question returns with its saved answer

  Rule: Use at least three characters. appears without completing the flow

    Scenario: Submit the short handle
      Given the public handle contains ab
      When I press Next in Internal validation
      Then Use at least three characters. appears without completing the flow

  Rule: Apply server error. This workspace is not available. appears and the answer stays intact

    Scenario: Apply server error
      Given I cleared the initial workspace error and chose Personal
      When I apply server error
      Then This workspace is not available. appears and the answer stays intact

  Rule: The external error disappears without clearing the answer

    Scenario: Choose Clear error
      Given Personal is selected and I applied the server error
      When I choose Clear error
      Then the external error disappears without clearing the answer

  Rule: The first item returns with Delegation selected and completion false

    Scenario: Choose Reset complete flow
      Given the completed flow has saved answers
      When I choose Reset complete flow
      Then the first item returns with Delegation selected and completion false
      And Another tool has its original Terminal draft

  Rule: Confirm the keyboard result offers Keep it and Change it

    Scenario: Press B
      Given the letter shortcuts have focus outside text
      When I press B
      Then Confirm the keyboard result offers Keep it and Change it

  Rule: Only Second choice is selected in Letters

    Scenario: Return to the saved letter choice
      Given B advanced Letters to Confirm the keyboard result
      When I choose Previous
      Then only Second choice is selected in Letters

  Rule: Type ABC. The field reads ABC and the three letter shortcuts do not run

    Scenario: Type ABC
      Given the custom text field has focus
      When I type ABC
      Then the field reads ABC and the three letter shortcuts do not run

  Rule: Press Right outside the text field. Question 1 of 2 stays active with no selected choice or draft

    Scenario: Press Right outside the text field
      Given the unanswered Letters group has focus outside the input and radio choices
      When I press Right outside the text field
      Then Question 1 of 2 stays active with no selected choice or draft
      And focus stays on Letters and no validation error appears

  Rule: Reject Enter with an empty answer. Question 1 of 2 stays active with no selected choice or draft

    Scenario: Reject Enter with an empty answer
      Given the focused Letters input is empty on Question 1 of 2
      When I press Enter
      Then Question 1 of 2 stays active with no selected choice or draft
      And no validation error appears

  Rule: Confirm the keyboard result shows Question 2 of 2 with Keep it and Change it

    Scenario: Press Enter
      Given the focused Letters input contains abc on Question 1 of 2
      When I press Enter
      Then Confirm the keyboard result shows Question 2 of 2 with Keep it and Change it

  Rule: Runtime becomes current

    Scenario: Choose Jump to runtime question
      Given the controlled example shows Delivery
      When I choose Jump to runtime question
      Then Runtime becomes current

  Rule: Delivery becomes question 2 of 3

    Scenario: Choose Cloud
      Given Runtime is open
      When I choose Cloud
      Then Delivery becomes question 2 of 3

  Rule: Environment offers Staging and Production

    Scenario: Skip Delivery on the Cloud path
      Given Delivery is question 2 of 3 after I chose Cloud
      When I choose Not now
      Then Environment offers Staging and Production

  Rule: Workspace setup opens with Cancel and the question content

    Scenario: Choose Open Questionnaire Dialog
      Given the dialog example is visible
      When I choose Open Questionnaire Dialog
      Then Workspace setup opens with Cancel and the question content

  Rule: The dialog closes without submitting a result

    Scenario: Choose Cancel
      Given Workspace setup is open
      When I choose Cancel
      Then the dialog closes without submitting a result

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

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

  Rule: Team becomes selected and the external error clears before the corrected submission

    Scenario: Choose Fix and submit again
      Given Personal has the workspace error and Complete flow has Question prompts selected
      When I press “Fix and submit again”
      Then Team becomes selected and the external error clears before the corrected submission
      And Question prompts stays selected in Complete flow

  Rule: Compact gains the selection mark without affecting the other questionnaire

    Scenario: Choose Compact
      Given the custom composition is visible
      When I choose Compact
      Then Compact gains the selection mark without affecting the other questionnaire

  Rule: Back, Not now, Continue and Finish belong to the custom example

    Scenario: Inspect the custom navigation
      Given the controlled example is open
      When I compare the available actions across questions
      Then Back, Not now, Continue and Finish belong to the custom example

  Rule: Letters asks “Choose an answer or type your own”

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

  Rule: Third choice becomes selected in Numbers and Second choice stays selected in Letters

    Scenario: Select the third numbered answer
      Given Second choice is selected in Letters and Numbers has focus
      When I press 3
      Then Third choice becomes selected in Numbers and Second choice stays selected in Letters

  Rule: Resize from start to the selected size with an existing answer. The toolbar shows the selected size with the menu closed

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
```

<!-- gallery-cases-end -->

```gherkin
Feature: Questionnaire Gallery story

  Rule: The user can correct a submitted answer

    Scenario: Correct a submitted answer
      Given Personal has the workspace error and Complete flow has Question prompts selected
      When I activate Fix and submit again
      Then the workspace submits Team after the error clears and Complete flow keeps Question prompts
```

<a id="scenario-reference-1"></a>

### Kit reference – Custom answer input takes priority over questionnaire shortcuts

```gherkin
Rule: Custom answer input takes priority over questionnaire shortcuts
Scenario: Type a custom answer without firing shortcuts
  Given I focus the field with the prompt "Type without triggering A, B, or C…"
  When I type ABC
  Then the field contains ABC
  And the letter shortcuts do not select any of the three preset answers
```

<a id="scenario-reference-2"></a>

### Kit reference – Setup opens over the current access card

```gherkin
Rule: Setup opens over the current access card
Scenario: Open the setup dialog without replacing the access card
  Given the Workspace access card asks who can use this workspace
  When I choose Open Questionnaire Dialog
  Then Workspace setup asks “Which workspace should we open?”
  And Personal precedes Team
  And Cancel appears in the footer
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Correct a submitted answer | The workspace submits Team after the error clears and Complete flow keeps Question prompts. |

## Scope

Own the example setup and observation needed to correct a submitted answer. The base and themed features own reusable behavior.

## Laws

L1. Resubmission contains the latest corrected answer.

## Invariants

I1. Correction preserves unrelated answers.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Complete flow | Each ordinary choice has a leading indicator. A selected single answer has a contrasting dot inside a primary circle. Multiple answers use Check in a rounded square. Unselected choices have empty outlines. |
| Shortcuts and keyboard | Letter or number badges align with the first answer line at the trailing edge. The selected mark stays at the leading edge. |

### Light · Complete flow, Validation and external errors

[![Light · Complete flow, Validation and external errors](../../../design/explorer-review/reference/light/54-questionnaire.jpg)](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

### Light · Navigation state (continued), Shortcuts and keyboard, Controlled current, conditional items, and custom actions (partial)

[![Light · Navigation state (continued), Shortcuts and keyboard, Controlled current, conditional items, and custom actions (partial)](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements and negative checks](../checks/04-acceptance/visuals.md) in both modes.
Run the [gallery scenarios](#scenarios) from a fresh example each time.
The last two sections have source evidence only.
