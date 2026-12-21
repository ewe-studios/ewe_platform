# Styled Settings

## Context

The themed control shows the Settings state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. General with Appearance, Font and Other (partial), Preferences and Application navigation](../../../design/explorer-review/reference/light/62-settings.jpg)](../../../design/explorer-review/reference/light/62-settings.jpg)

Light theme. General with Appearance, Font and Other (partial), Preferences and Application navigation. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Settings

  Rule: The row label and value control remain visible inside the tinted row

    Scenario: Inspect its setting page
      Given the reveal command highlights Auto Update and keeps keyboard focus
      When I inspect its setting page
      Then the row label and value control remain visible inside the tinted row
```

## Verbs (actions)

I inspect its setting page.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect its setting page, the row label and value control remain visible inside the tinted row.

## Invariants

The highlighted row exposes its label and current value.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
