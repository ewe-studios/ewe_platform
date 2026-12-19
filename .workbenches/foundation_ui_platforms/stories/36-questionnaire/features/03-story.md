# Questionnaire · Gallery story

<!-- kit-reference-start -->
## Kit reference for Questionnaire

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: Custom answer input takes priority over questionnaire shortcuts
Scenario: Type a custom answer without firing shortcuts
  Given I focus the field with the prompt "Type without triggering A, B, or C…"
  When I type ABC
  Then the field contains ABC
  And the letter shortcuts do not select any of the three preset answers
```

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

```gherkin
Rule: Setup opens over the current access card
Scenario: Open the setup dialog without replacing the access card
  Given the Workspace access card asks who can use this workspace
  When I choose Open Questionnaire Dialog
  Then Workspace setup asks “Which workspace should we open?”
  And Personal precedes Team
  And Cancel appears in the footer
```

![Navigation state includes the reset control and the event history.](../../../design/explorer-review/reference/states/kit-questionnaire-nav.png)

![Card and Dialog composition precedes Custom choice composition.](../../../design/explorer-review/reference/states/kit-questionnaire-end.png)

<!-- kit-reference-end -->

## Context

The Kit registers [QuestionnaireStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L120) for Questionnaire. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Questionnaire Gallery story

  Rule: The user can correct a submitted answer

    Scenario: Correct a submitted answer
      Given Personal has the workspace error and Complete flow has Question prompts selected
      When I activate Fix and submit again
      Then the workspace submits Team after the error clears and Complete flow keeps Question prompts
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
Run the [gallery scenarios](../checks/04-acceptance/gallery.feature) from a fresh example each time.
The last two sections have source evidence only.
