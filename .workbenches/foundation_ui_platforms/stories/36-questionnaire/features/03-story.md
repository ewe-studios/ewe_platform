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

### Type a custom answer without firing shortcuts

The three choices read First choice, Second choice and Third choice. Up and Down include the freeform answer in the focus order.

```gherkin
Scenario: Type a custom answer without firing shortcuts
  Given I focus the field with the prompt "Type without triggering A, B, or C…"
  When I type ABC
  Then the field contains ABC
  And the letter shortcuts do not select any of the three preset answers
```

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
