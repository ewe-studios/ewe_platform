# DatePicker · Base behavior

## Context

The headless contract lets a caller choose and confirm a date range. The base reference defines behavior before the themed component presents it.

These scenarios cover the [Foundation application fixture](../checks/04-acceptance/confirmation.feature).

## Scenarios

```gherkin
Feature: DatePicker Base behavior

  Rule: The user can complete an initially empty range

    Scenario: Complete an initially empty range
      Given the draft has the start date 29 February 2028
      When I choose 3 March as the end date
      Then the draft contains both endpoints in date order
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Complete an initially empty range | The draft contains both endpoints in date order. |

## Scope

Own the state and emitted effects needed to complete an initially empty range. The themed component owns drawing and focus appearance.

## Laws

L1. A range can be confirmed only when both valid endpoints exist.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
