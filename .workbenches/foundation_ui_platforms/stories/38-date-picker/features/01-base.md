# DatePicker · Base behavior

## Context

The headless contract lets a caller choose a date range. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: DatePicker Base behavior

  Rule: The user can complete an initially empty range

    Scenario: Complete an initially empty range
      Given the draft has the start date 29 February 2028
      When I choose 3 March as the end date
      Then the picker accepts both endpoints in date order
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Complete an initially empty range | The picker accepts both endpoints in date order. |

## Scope

Own the state and emitted effects needed to complete an initially empty range. The themed component owns drawing and focus appearance.

## Laws

L1. The second valid date emits one complete range. The first date emits no change.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
