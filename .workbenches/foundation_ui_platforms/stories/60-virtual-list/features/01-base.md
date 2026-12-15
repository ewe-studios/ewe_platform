# VirtualList — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Request row 50.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The visible range includes row 50 and excludes row 1.

## Invariants

- Every visible item belongs to the selected data set.

## Scenarios

```gherkin
Rule: The visible range includes row 50 and excludes row 1

  Scenario: The visible range includes row 50 and excludes row 1
    Given The virtual list contains 1000 fixed-height rows
    When I request row 50
    Then The visible range includes row 50 and excludes row 1
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
