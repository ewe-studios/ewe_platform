# Styled Menu

## Context

The themed control shows the Menu state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

Destructive Actions shows Copy and Search with matching icons, then plain Rename.
A separator precedes Close, Delete and Delete Permanently. Close and Delete use the danger color. Delete Permanently uses the muted color.
Close uses Close. The final two use Delete. Only the final row rejects activation.

<!-- story-kit-preview-start -->
[![Light theme. Popup Menu, Context Menu, Scrollable](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

Light theme. Popup Menu, Context Menu, Scrollable. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Menu

  Rule: The disabled row is visually distinct and cannot take activation

    Scenario: Inspect the open menu
      Given enabled actions appear beside the disabled Delete Permanently row
      When I inspect the open menu
      Then the disabled row is visually distinct and cannot take activation
```

## Verbs (actions)

I inspect the open menu.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the open menu, the disabled row is visually distinct and cannot take activation.

## Invariants

Disabled actions remain visibly distinguishable.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
