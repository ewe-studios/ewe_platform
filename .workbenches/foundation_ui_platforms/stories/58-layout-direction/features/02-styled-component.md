# LayoutDirection — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Change from left-to-right to right-to-left.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Start padding moves to the right and the chevron points left.

## Invariants

- Direction changes preserve the original field values.

## Scenarios

```gherkin
Rule: Start padding moves to the right and the chevron points left

  Scenario: Start padding moves to the right and the chevron points left
    Given Logical start padding and a forward chevron follow the current direction
    When I change from left-to-right to right-to-left
    Then Start padding moves to the right and the chevron points left
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 40-layout-direction](../../../design/explorer-review/reference/light/40-layout-direction.jpg)
