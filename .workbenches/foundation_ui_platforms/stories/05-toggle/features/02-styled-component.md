# Styled Toggle

## Context

The themed control shows the Toggle state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Variants, Group, Single selection](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

Light theme. Default, Variants, Group, Single selection. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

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

Use the [Kit measurements](../checks/04-acceptance/visuals.md).
Show Star without a caption. Show Bell, Inbox and Check twice, first as Ghost and then as Outline.
Keep text segments joined for formatting and period. Keep the density choices separate.
