# Questionnaire · Base behavior

## Context

The headless contract lets a caller correct a rejected answer and retain earlier answers. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: Questionnaire Base behavior

  Rule: The user can retain earlier answers after correction

    Scenario: Retain earlier answers after correction
      Given Name holds Pat and Runtime has a rejected answer
      When I correct the Runtime answer
      Then the result contains Pat and the corrected Runtime answer
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Retain earlier answers after correction | The result contains Pat and the corrected Runtime answer. |

## Scope

Own the state and emitted effects needed to retain earlier answers after correction. The themed component owns drawing and focus appearance.

## Laws

L1. An external error belongs to its target question.

## Invariants

I1. Correction preserves unrelated answers.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
