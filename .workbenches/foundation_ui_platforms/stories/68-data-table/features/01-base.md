# DataTable — Base

## Context

Test the identifier (ID) sort in the delegate without a window.
Keep this test separate from the gallery. The gallery exposes sorting on Symbol, Chg, Chg% and Price.



## Verbs (actions)

- Sort that column in descending order.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- ID 9 appears before ID 4.

## Invariants

- Each record keeps its symbol and price. Sorting twice in the same direction preserves the order.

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
