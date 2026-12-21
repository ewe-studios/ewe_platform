# WindowBorder — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Render its outline.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The tiled left edge has no outer inset.

## Invariants

- A tiled edge has no outer inset.

## Scenarios

```gherkin
Rule: The tiled left edge has no outer inset

  Scenario: The tiled left edge has no outer inset
    Given A window has a tiled left edge
    When I render its outline
    Then The tiled left edge has no outer inset
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
