# StatusBar — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Activate the line and column control.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Its handler receives one invocation.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: Its handler receives one invocation

  Scenario: Its handler receives one invocation
    Given The line and column action has one handler
    When I activate the line and column control
    Then Its handler receives one invocation
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
