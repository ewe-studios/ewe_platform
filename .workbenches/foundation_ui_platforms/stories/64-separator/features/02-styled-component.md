# Separator — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Render it next to the dashed variant.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The labels remain readable and the line patterns differ.

## Invariants

- The separator preserves the order of the adjacent items.

## Scenarios

```gherkin
Rule: The labels remain readable and the line patterns differ

  Scenario: The labels remain readable and the line patterns differ
    Given A horizontal separator has the label With Label
    When I render it next to the dashed variant
    Then The labels remain readable and the line patterns differ
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 61-separator](../../../design/explorer-review/reference/light/61-separator.jpg)
