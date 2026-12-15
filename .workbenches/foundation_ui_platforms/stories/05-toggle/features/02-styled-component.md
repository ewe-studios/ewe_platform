# Styled Toggle

## Context

The themed control shows the Toggle state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 80-toggle](../../../design/explorer-review/reference/light/80-toggle.jpg)

## Scenarios

```gherkin
Feature: Styled Toggle

  Rule: The star shows its pressed treatment and focus remains visible

    Scenario: Press Space on Favorite
      Given the Favorite star is clear
      When I press Space on Favorite
      Then the star shows its pressed treatment and focus remains visible
```

## Verbs (actions)

I press Space on Favorite.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I press Space on Favorite, the star shows its pressed treatment and focus remains visible.

## Invariants

Focus and pressed state remain independently visible.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
