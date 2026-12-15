# DataTable — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Sort that column in descending order.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- ID 9 appears before ID 4.

## Invariants

- Scrolling leaves the column order unchanged.

## Scenarios

```gherkin
Rule: ID 9 appears before ID 4

  Scenario: ID 9 appears before ID 4
    Given The ID column has rows with IDs 4 and 9
    When I sort that column in descending order
    Then ID 9 appears before ID 4
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
