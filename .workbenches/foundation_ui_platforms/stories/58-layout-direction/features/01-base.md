# LayoutDirection — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Change the form from left-to-right to right-to-left.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The same input retains its focus and search term.

## Invariants

- Direction changes preserve the original field values.

## Scenarios

```gherkin
Rule: The same input retains its focus and search term

  Scenario: The same input retains its focus and search term
    Given A named form input has focus and contains a search term
    When I change the form from left-to-right to right-to-left
    Then The same input retains its focus and search term
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
