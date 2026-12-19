# Questionnaire · Base behavior

## Context

The headless contract lets a caller correct a rejected answer and retain earlier answers. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Complete flow, Validation and external errors](../../../design/explorer-review/reference/light/54-questionnaire.jpg)](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Questionnaire Base behavior

  Rule: The user can retain earlier answers after correction

    Scenario: Retain earlier answers after correction
      Given Question prompts is selected and the workspace has an external error
      When I fix the workspace answer and submit again
      Then the workspace submits Team and Question prompts stays selected in Complete flow
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: A corrected submission retains earlier answers

    Scenario: Correct Runtime while retaining Pat
      Given the application questionnaire has Name set to Pat and a rejected Runtime answer
      When I correct the Runtime answer
      Then the emitted result contains Pat and the corrected Runtime answer

    Scenario: Submit the corrected answer with earlier selections
      Given an answered draft displays a server error in Validation and external errors
      And the draft contains earlier selections
      When I activate Fix and submit again
      Then the emitted result contains the corrected answer and the earlier selections
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Retain earlier answers after correction | The workspace submits Team and Question prompts stays selected in Complete flow. |

## Scope

Own the state and emitted effects needed to retain earlier answers after correction. The themed component owns drawing and focus appearance.

## Laws

L1. An external error belongs to its target question.

## Invariants

I1. Correction preserves unrelated answers.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
