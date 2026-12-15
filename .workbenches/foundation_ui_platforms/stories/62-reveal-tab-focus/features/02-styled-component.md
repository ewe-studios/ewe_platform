# RevealTabFocus — Styled component

## Context

Check the rendered layout and state.



## Verbs (actions)

- Press Shift+Tab to reach a clipped Field 8.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Field 8 appears with focus inside both scroll areas.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 8 appears with focus inside both scroll areas

  Scenario: Field 8 appears with focus inside both scroll areas
    Given Field 9 has focus inside the inner scroll area
    When I press Shift+Tab to reach a clipped Field 8
    Then Field 8 appears with focus inside both scroll areas
```



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 58-reveal-tab-focus](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)
