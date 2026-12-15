# VirtualList — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Align row 25 to the center.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Row 25 appears in the middle of the viewport.

## Invariants

- Every visible item belongs to the selected data set.

## Scenarios

```gherkin
Rule: Row 25 appears in the middle of the viewport

  Scenario: Row 25 appears in the middle of the viewport
    Given The viewport is shorter than the content
    When I align row 25 to the center
    Then Row 25 appears in the middle of the viewport
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 84-virtuallist](../../../design/explorer-review/reference/light/84-virtuallist.jpg)
