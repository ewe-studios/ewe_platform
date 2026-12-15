# DataTable — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Scroll the center columns horizontally.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The pinned columns stay visible and each stripe still follows its row.

## Invariants

- Scrolling leaves the column order unchanged.

## Scenarios

```gherkin
Rule: The pinned columns stay visible and each stripe still follows its row

  Scenario: The pinned columns stay visible and each stripe still follows its row
    Given A table has pinned columns and striped body rows
    When I scroll the center columns horizontally
    Then The pinned columns stay visible and each stripe still follows its row
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 20-datatable](../../../design/explorer-review/reference/light/20-datatable.jpg)
