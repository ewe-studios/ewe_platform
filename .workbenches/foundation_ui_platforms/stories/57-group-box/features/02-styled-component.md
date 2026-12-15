# GroupBox — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Render both groups.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Only the outlined fixture has a visible outline and both keep their headings.

## Invariants

- Changing an option leaves neighboring option values intact.

## Scenarios

```gherkin
Rule: Only the outlined fixture has a visible outline and both keep their headings

  Scenario: Only the outlined fixture has a visible outline and both keep their headings
    Given Default and Outlined groups contain the same controls
    When I render both groups
    Then Only the outlined fixture has a visible outline and both keep their headings
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 32-groupbox](../../../design/explorer-review/reference/light/32-groupbox.jpg)
