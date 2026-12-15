# List — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Display the section.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The row shows selection and the title stays above the row.

## Invariants

- Selection identifies a record independently of the viewport offset.

## Scenarios

```gherkin
Rule: The row shows selection and the title stays above the row

  Scenario: The row shows selection and the title stays above the row
    Given A list section has a title and a selected row
    When I display the section
    Then The row shows selection and the title stays above the row
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 41-list](../../../design/explorer-review/reference/light/41-list.jpg)
