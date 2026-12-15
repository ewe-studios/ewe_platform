# Table — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Display INV004 in the bordered table.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The amount remains aligned with other amounts and the border encloses the cells.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: The amount remains aligned with other amounts and the border encloses the cells

  Scenario: The amount remains aligned with other amounts and the border encloses the cells
    Given An invoice has a right-aligned amount and a wrapped payment method
    When I display INV004 in the bordered table
    Then The amount remains aligned with other amounts and the border encloses the cells
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 74-table](../../../design/explorer-review/reference/light/74-table.jpg)
