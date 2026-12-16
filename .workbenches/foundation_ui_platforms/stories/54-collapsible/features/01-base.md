# Collapsible — Base

## Context

Check independent folder states.

## Verbs (actions)

- Open only the outer group.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- ui stays closed above login_form.rs and main.rs.

## Invariants

- A child group keeps its own expanded state.

## Scenarios

```gherkin
Rule: ui stays closed above login_form.rs and main.rs

  Scenario: ui stays closed above login_form.rs and main.rs
    Given I closed components with ui closed
    When I reopen components
    Then ui stays closed above login_form.rs and main.rs

  Scenario: Preserve an open child
    Given I open ui under components
    When I close components
    Then only main.rs remains and ui rejects activation
    When I reopen components
    Then ui still shows button.rs, card.rs and dialog.rs
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
