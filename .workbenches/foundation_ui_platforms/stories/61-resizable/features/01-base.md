# Resizable — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Drag the divider until the first pane would be smaller than its minimum.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The first pane stops at 100 pixels.

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The first pane stops at 100 pixels

  Scenario: The first pane stops at 100 pixels
    Given Two panes start at 200 pixels and the first has a 100 pixel minimum
    When I drag the divider until the first pane would be smaller than its minimum
    Then The first pane stops at 100 pixels
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
