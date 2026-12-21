# Styled Pagination

## Context

The themed control shows the Pagination state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Visible Pages, Compact Style, Disabled](../../../design/explorer-review/reference/light/51-pagination.jpg)](../../../design/explorer-review/reference/light/51-pagination.jpg)

Light theme. Default, Visible Pages, Compact Style, Disabled. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Pagination

  Rule: The theme marks page three as current

    Scenario: Inspect the numbered controls
      Given page three is current in a five-page strip
      When I inspect the numbered controls
      Then the theme marks page three as current
```

## Verbs (actions)

I inspect the numbered controls.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the numbered controls, the theme marks page three as current.

## Invariants

Only the current page number has the selected treatment.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
