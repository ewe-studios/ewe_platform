# Input · Base behavior

## Context

The headless contract lets a caller enter a phone number and check its underlying digits. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: Input Base behavior

  Rule: The user can normalize phone entry

    Scenario: Normalize phone entry
      Given the phone field is empty
      When I enter 4155550198
      Then the raw value is 4155550198

    Scenario: Reject punctuation
      Given the suffix field contains A9
      When I paste !
      Then the field still contains A9
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Normalize phone entry | The raw value is 4155550198. |
| Reject punctuation | Typing or pasting ! leaves A9 unchanged. |

## Scope

Own the state and emitted effects for phone masks, suffix validation, selection and suggestion matching. The themed component owns drawing and focus appearance.

## Laws

L1. A mask inserts punctuation only in the displayed value.

## Invariants

I1. Formatting preserves the raw value.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
