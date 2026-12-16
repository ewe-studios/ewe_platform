# Tabs — Base

## Context

Check the state or output without rendering a window.



## Verbs (actions)

- Activate Profile.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Account stays selected.

## Invariants

- One enabled tab stays selected throughout a rejected activation.

## Scenarios

```gherkin
Rule: Account stays selected

  Scenario: Account stays selected
    Given Account is selected and Profile is disabled
    When I activate Profile
    Then Account stays selected
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

## Shared state checks

Reject a disabled action without changing the current position.
Use the same position in each linked strip. Use a separate position and increasing numbers for Dynamic Tabs.
Check [the dynamic examples](../checks/04-acceptance/gallery.feature) after each action.
