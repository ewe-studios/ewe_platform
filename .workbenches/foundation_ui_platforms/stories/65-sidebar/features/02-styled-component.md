# Sidebar — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Collapse it.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The collapsed icon rail appears on the right.

## Invariants

- The selected route retains its identity after a sidebar placement change.

## Scenarios

```gherkin
Rule: The collapsed icon rail appears on the right

  Scenario: The collapsed icon rail appears on the right
    Given The open sidebar is on the right in Icon mode
    When I collapse it
    Then The collapsed icon rail appears on the right
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 66-sidebar](../../../design/explorer-review/reference/light/66-sidebar.jpg)
