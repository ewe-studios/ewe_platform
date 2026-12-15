# Accordion — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Render its closed neighbor.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The border and icons distinguish the header from its answer.

## Invariants

- Opening an item in single mode leaves at most one item open.

## Scenarios

```gherkin
Rule: The border and icons distinguish the header from its answer

  Scenario: The border and icons distinguish the header from its answer
    Given Bordered mode shows one open item with an icon
    When I render its closed neighbor
    Then The border and icons distinguish the header from its answer
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 02-accordion](../../../design/explorer-review/reference/light/02-accordion.jpg)
