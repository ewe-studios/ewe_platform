# Collapsible — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Expand the row.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The detail appears under its trigger and the indicator changes direction.

## Invariants

- A child group keeps its own expanded state.

## Scenarios

```gherkin
Rule: The detail appears under its trigger and the indicator changes direction

  Scenario: The detail appears under its trigger and the indicator changes direction
    Given A row trigger is closed
    When I expand the row
    Then The detail appears under its trigger and the indicator changes direction
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 16-collapsible](../../../design/explorer-review/reference/light/16-collapsible.jpg)
