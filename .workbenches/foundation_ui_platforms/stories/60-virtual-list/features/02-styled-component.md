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

- [Kit visual references](../research/01-source.md#reference-images)

Use the [Kit measurements and five grid states](../checks/04-acceptance/visuals.md) and [17 gallery examples](../checks/04-acceptance/gallery.feature).
Compare rows 24 and 26 around row 25. Check cell dimensions, spacing and clipping.
