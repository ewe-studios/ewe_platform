# Styled Slider

## Context

The themed control shows the Slider state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Range, Reverse, Duration, Color temperature, Color Picker (partial)](../../../design/explorer-review/reference/light/68-slider.jpg)](../../../design/explorer-review/reference/light/68-slider.jpg)

Light theme. Default, Range, Reverse, Duration, Color temperature, Color Picker (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Slider

  Rule: The selected fill runs between the two thumbs

    Scenario: Inspect the track
      Given a range slider has its lower thumb at 25 and its upper thumb at 75
      When I inspect the track
      Then the selected fill runs between the two thumbs
```

## Verbs (actions)

I inspect the track.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the track, the selected fill runs between the two thumbs.

## Invariants

The active fill follows the selected interval.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

Use 25 and 75 only in the isolated example. Compare the gallery at 12 and 45 with [Section measurements and visual checks](../checks/04-acceptance/visuals.md).
