# Styled Select

## Context

The themed control shows the Select state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)](../../../design/explorer-review/reference/light/60-select.jpg)](../../../design/explorer-review/reference/light/60-select.jpg)

Light theme. Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Select

  Rule: The focused row and selected row have distinct indicators

    Scenario: Move focus to Go without confirming
      Given Language is open with Rust selected
      When I move focus to Go without confirming
      Then the focused row and selected row have distinct indicators
```

## Verbs (actions)

I move focus to Go without confirming.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I move focus to Go without confirming, the focused row and selected row have distinct indicators.

## Invariants

A focused row may differ from the confirmed selection.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
