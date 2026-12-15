# Questionnaire · Themed component

## Context

The themed Questionnaire presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Questionnaire Themed component

  Rule: The user can attach an error to its question

    Scenario: Attach an error to its question
      Given a server error targets Runtime
      When I view that question
      Then its error appears next to its answer
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Attach an error to its question | Its error appears next to its answer. |

## Scope

Own the appearance and accessibility needed to attach an error to its question. The base contract owns value changes and effects.

## Laws

L1. An error remains associated with the affected answer control.

## Invariants

I1. Correction preserves unrelated answers.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
