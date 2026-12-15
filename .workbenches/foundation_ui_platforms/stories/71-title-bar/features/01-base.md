# TitleBar — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Activate Close once.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The window receives one close request.

## Invariants

- Starting a window move preserves the title.

## Scenarios

```gherkin
Rule: The window receives one close request

  Scenario: The window receives one close request
    Given A desktop window has one Close handler
    When I activate Close once
    Then The window receives one close request
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
