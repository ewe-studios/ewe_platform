# Form · Base behavior

## Context

The headless contract lets a caller edit one form field while retaining neighboring drafts. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

## Scenarios

```gherkin
Feature: Form Base behavior

  Rule: The user can change only email

    Scenario: Change only email
      Given Email, Bio and birthday have drafts
      When I replace Email with pat@example.test
      Then Email changes and Bio and birthday retain their drafts
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Change only email | Email changes and Bio and birthday retain their drafts. |

## Scope

Own the state and emitted effects needed to change only email. The themed component owns drawing and focus appearance.

## Laws

L1. Changing one field changes only its own draft.

## Invariants

I1. Field identity stays stable across layout changes.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
