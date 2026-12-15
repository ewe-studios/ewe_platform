# Tree — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Select the child.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The child becomes selected and the parent stays expanded.

## Invariants

- The child keeps its parent and depth after selection.

## Scenarios

```gherkin
Rule: The child becomes selected and the parent stays expanded

  Scenario: The child becomes selected and the parent stays expanded
    Given A folder has one child and is expanded
    When I select the child
    Then The child becomes selected and the parent stays expanded
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
