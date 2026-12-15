# StatusBar — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Render the status bar.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The main branch and UTF-8 appear in their assigned regions.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: The main branch and UTF-8 appear in their assigned regions

  Scenario: The main branch and UTF-8 appear in their assigned regions
    Given Editor has a branch at the start and encoding at the end
    When I render the status bar
    Then The main branch and UTF-8 appear in their assigned regions
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 71-statusbar](../../../design/explorer-review/reference/light/71-statusbar.jpg)
