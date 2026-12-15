# GridLayout — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Drag the first card into the occupied cell.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The two cards finish in separate cells.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

## Scenarios

```gherkin
Rule: The two cards finish in separate cells

  Scenario: The two cards finish in separate cells
    Given Two cards occupy adjoining cells and collision prevention is on
    When I drag the first card into the occupied cell
    Then The two cards finish in separate cells
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
