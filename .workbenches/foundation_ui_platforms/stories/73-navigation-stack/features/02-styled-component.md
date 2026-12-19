# NavigationStack — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Inspect the view after the transition completes.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Photos is the only visible page.

## Invariants

- The root stays present after a Back action at the root.

## Scenarios

```gherkin
Rule: Photos is the only visible page

  Scenario: Photos is the only visible page
    Given A page transition is active from Notes to Photos
    When I inspect the view after the transition completes
    Then Photos is the only visible page
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
