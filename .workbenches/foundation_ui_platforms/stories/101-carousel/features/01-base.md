# Feature: Carousel — Base

## Context

This example tracks the ordered items and current position. Observe the result without a window or theme.

## Scenarios

```gherkin
Feature: Move through a collection

  Rule: One bounded move changes the position by at most one

    Scenario: B1 — I choose Next
      Given the first of three items is active
      When I choose Next
      Then the second item becomes active

    Scenario: B2 — I try Next at the last item without looping
      Given the bounded collection shows item three of three
      When I try Next at the last item without looping
      Then the last item stays active
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I choose Next | the second item becomes active |
| B2 | I try Next at the last item without looping | the last item stays active |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. One bounded move changes the position by at most one.

## Invariants

I1. One bounded move changes the position by at most one.
I2. Repeating an observation leaves the ordered items and current position unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
