# Scrollbar — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Drag the vertical thumb to the end.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The last row appears and the horizontal offset stays fixed.

## Invariants

- Moving one thumb preserves the offset on the other axis.

## Scenarios

```gherkin
Rule: The last row appears and the horizontal offset stays fixed

  Scenario: The last row appears and the horizontal offset stays fixed
    Given Both axes overflow and the vertical thumb is at the top
    When I drag the vertical thumb to the end
    Then The last row appears and the horizontal offset stays fixed
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
