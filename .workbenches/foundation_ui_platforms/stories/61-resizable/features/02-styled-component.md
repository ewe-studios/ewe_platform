# Resizable — Styled component

## Context

Check the rendered layout and state.

## Verbs (actions)

- Drag the divider to the right.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The left pane grows and the right pane shrinks.

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The left pane grows and the right pane shrinks

  Scenario: The left pane grows and the right pane shrinks
    Given Two horizontal panes share a divider
    When I drag the divider to the right
    Then The left pane grows and the right pane shrinks
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
