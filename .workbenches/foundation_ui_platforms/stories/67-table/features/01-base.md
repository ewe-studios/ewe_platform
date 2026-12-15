# Table — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Lay out the header and body.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- INV001 keeps Paid and Credit Card in the two cells under Status.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: INV001 keeps Paid and Credit Card in the two cells under Status

  Scenario: INV001 keeps Paid and Credit Card in the two cells under Status
    Given The Status header spans status and payment method
    When I lay out the header and body
    Then INV001 keeps Paid and Credit Card in the two cells under Status
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
