# Scroll — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Scroll to the end of the vertical axis.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The final content is visible and stays within the viewport bounds.

## Invariants

- Scrolling leaves the perpendicular offset unchanged.

## Scenarios

```gherkin
Rule: The final content is visible and stays within the viewport bounds

  Scenario: The final content is visible and stays within the viewport bounds
    Given The content exceeds the viewport height
    When I scroll to the end of the vertical axis
    Then The final content is visible and stays within the viewport bounds
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 59-scrollbar](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
