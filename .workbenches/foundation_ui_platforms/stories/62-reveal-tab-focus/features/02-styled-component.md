# RevealTabFocus — Styled component

## Context

Check the rendered layout and state.

## Verbs (actions)

- Press Shift+Tab to reach a clipped Field 8.

## Scope

Use the [Kit geometry](../checks/04-acceptance/visuals.md). Only the light theme has a reference capture.

## Laws

- Field 8 appears with focus inside both scroll areas.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 8 appears with focus inside both scroll areas

  Scenario: Field 8 appears with focus inside both scroll areas
    Given Field 9 has focus and the inner viewport clips Field 8 above it
    When I press Shift+Tab
    Then Field 8 appears with focus inside both scroll areas
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
