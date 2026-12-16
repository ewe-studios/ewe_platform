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
    Given search has focus and contains كتاب
    And الإعدادات is selected, the name is ليلى and volume is 100
    And notifications are off and تذكرني is checked
    When I change the global direction twice without moving focus
    Then search keeps focus and كتاب after each change
    And the selected tab, name, volume and choices stay unchanged
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
