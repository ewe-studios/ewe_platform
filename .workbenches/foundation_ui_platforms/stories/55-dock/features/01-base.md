# Dock — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Restore the saved layout.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Preview returns beside Editor.

## Invariants

- Restoring a layout uses the saved arrangement.

## Scenarios

```gherkin
Rule: Preview returns beside Editor

  Scenario: Preview returns beside Editor
    Given The saved layout has Preview beside Editor and the current layout has Preview elsewhere
    When I restore the saved layout
    Then Preview returns beside Editor
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
