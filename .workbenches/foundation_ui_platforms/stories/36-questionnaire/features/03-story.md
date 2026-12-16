# Questionnaire · Gallery story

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
