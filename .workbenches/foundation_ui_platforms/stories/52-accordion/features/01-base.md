# Accordion — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Activate a different enabled section.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Only the second section is open.

## Invariants

- Opening an item in single mode leaves at most one item open.

## Scenarios

```gherkin
Rule: Only the second section is open

  Scenario: Only the second section is open
    Given One section is open and single mode is active
    When I activate a different enabled section
    Then Only the second section is open
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
