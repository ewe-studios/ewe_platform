# GroupBox — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Change Product updates within the group.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The other two choices keep their values.

## Invariants

- Changing an option leaves neighboring option values intact.

## Scenarios

```gherkin
Rule: The other two choices keep their values

  Scenario: The other two choices keep their values
    Given A group contains three notification choices
    When I change Product updates within the group
    Then The other two choices keep their values
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
