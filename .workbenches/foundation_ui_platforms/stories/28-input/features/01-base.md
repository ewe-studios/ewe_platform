# Input · Base behavior

## Context

The headless contract lets a caller enter a phone number and check its underlying digits. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: Input Base behavior

  Rule: The user can normalize phone entry

    Scenario: Normalize phone entry
      Given the phone field is empty
      When I enter 4155550123
      Then the raw value is 4155550123
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Normalize phone entry | The raw value is 4155550123. |

## Scope

Own the state and emitted effects needed to normalize phone entry. The themed component owns drawing and focus appearance.

## Laws

L1. A mask inserts punctuation only in the displayed value.

## Invariants

I1. Formatting preserves the raw value.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
