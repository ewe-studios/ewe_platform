# Styled Stepper

## Context

The themed control shows the Stepper state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center](../../../design/explorer-review/reference/light/72-stepper.jpg)](../../../design/explorer-review/reference/light/72-stepper.jpg)

Light theme. Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Stepper

  Rule: The first two circles share the primary fill and keep numbers 1 and 2

    Scenario: Examine their markers
      Given the first step is complete and the second is active
      When I examine their markers
      Then the first two circles share the primary fill and keep numbers 1 and 2
```

## Verbs (actions)

I examine their markers.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I examine their markers, the first two circles share the primary fill and keep numbers 1 and 2.

## Invariants

At Medium, dark circles keep their own numbers or icons. Only one step is current.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
