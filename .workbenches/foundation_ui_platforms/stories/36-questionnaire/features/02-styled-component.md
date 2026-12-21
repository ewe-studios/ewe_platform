# Questionnaire · Themed component

## Context

The themed Questionnaire presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Complete flow, Validation and external errors](../../../design/explorer-review/reference/light/54-questionnaire.jpg)](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

Light theme. Complete flow, Validation and external errors. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Questionnaire Themed component

  Rule: The user can attach an error to its question

    Scenario: Attach an error to its question
      Given a server error targets the workspace question
      When I view that question
      Then both workspace choices have red borders and the error appears below Team
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: A server validation error stays with the question it names

    Scenario: Show the Runtime error beside the Runtime answer
      Given the application questionnaire has Runtime and Workspace answers
      When the server returns "Choose a supported runtime" for Runtime
      Then that message appears beside the Runtime answer
      And no error appears beside the Workspace answer
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Attach an error to its question | Both workspace choices have red borders and the error appears below Team. |

## Scope

Own the appearance and accessibility needed to attach an error to its question. The base contract owns value changes and effects.

## Laws

L1. An error remains associated with the affected answer control.

## Invariants

I1. Correction preserves unrelated answers.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
