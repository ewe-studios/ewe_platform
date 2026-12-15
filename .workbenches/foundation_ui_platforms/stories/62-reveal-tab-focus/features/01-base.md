# RevealTabFocus — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Press Tab.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Field 5 has focus and both clipping regions expose it.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 5 has focus and both clipping regions expose it

  Scenario: Field 5 has focus and both clipping regions expose it
    Given Focus is on Field 4 and Field 5 is clipped
    When I press Tab
    Then Field 5 has focus and both clipping regions expose it
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
