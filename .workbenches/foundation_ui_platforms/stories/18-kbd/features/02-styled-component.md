# Styled Kbd

## Context

The themed control shows the Kbd state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Outlined, Label](../../../design/explorer-review/reference/light/38-kbd.jpg)](../../../design/explorer-review/reference/light/38-kbd.jpg)

Light theme. Default, Outlined, Label. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Kbd

  Rule: Only the outlined hint has a border

    Scenario: Inspect their boundaries
      Given the outlined Enter hint appears beside the plain Enter hint
      When I inspect their boundaries
      Then only the outlined hint has a border
```

## Verbs (actions)

I inspect their boundaries.

## Scope

Display static text without a separate icon or interactive state. The gallery owns its example data.

## Laws

When I inspect their boundaries, only the outlined hint has a border.

## Invariants

The border follows the outline setting.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

## Visible states

Compare all eight plain hints with the [Kit measurements](../checks/04-acceptance/visuals.md).
Outline both letter shortcuts and Enter in the second group. Keep their text unchanged.
In Label, outline only Enter / Tab. Preserve the range and both arrows.
Check the muted fill, one-pixel borders, centered text and complete hints after wrapping.
