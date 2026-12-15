# Scroll — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Scroll only horizontally.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The horizontal offset changes and the vertical offset stays zero.

## Invariants

- Scrolling leaves the perpendicular offset unchanged.

## Scenarios

```gherkin
Rule: The horizontal offset changes and the vertical offset stays zero

  Scenario: The horizontal offset changes and the vertical offset stays zero
    Given Both axes overflow and both offsets are at zero
    When I scroll only horizontally
    Then The horizontal offset changes and the vertical offset stays zero
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
