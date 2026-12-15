# Collapsible — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Open only the outer group.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The inner group remains closed.

## Invariants

- A child group keeps its own expanded state.

## Scenarios

```gherkin
Rule: The inner group remains closed

  Scenario: The inner group remains closed
    Given An outer group contains a closed inner group
    When I open only the outer group
    Then The inner group remains closed
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
