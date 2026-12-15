# Dock — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Collapse the bottom dock.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The content retracts and the bottom tab strip stays available.

## Invariants

- Restoring a layout uses the saved arrangement.

## Scenarios

```gherkin
Rule: The content retracts and the bottom tab strip stays available

  Scenario: The content retracts and the bottom tab strip stays available
    Given The bottom dock contains Terminal and Problems
    When I collapse the bottom dock
    Then The content retracts and the bottom tab strip stays available
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 25-dock](../../../design/explorer-review/reference/light/25-dock.jpg)
