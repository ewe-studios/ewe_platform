# Styled Switch

## Context

The themed control shows the Switch state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Long labels, Disabled, Color](../../../design/explorer-review/reference/light/73-switch.jpg)](../../../design/explorer-review/reference/light/73-switch.jpg)

Light theme. Default, Long labels, Disabled, Color. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Switch

  Rule: Their thumb positions distinguish on from off

    Scenario: Compare their tracks and thumb positions
      Given an on switch and an off switch are visible
      When I compare their tracks and thumb positions
      Then the on thumb sits at the right and the off thumb sits at the left
      And both thumbs keep a two-pixel inset

    Scenario: Compare long labels at Medium
      Given both episode settings wrap in a 320 pixel card
      When I turn transcription on
      Then both tracks stay 36 by 20 pixels
      And the disabled download stays on

    Scenario: Compare semantic colors
      Given Success and Disabled start green and Destructive starts neutral
      When I turn Destructive on
      Then its track turns red
      And Disabled keeps a faded green track and an opaque thumb
```

## Verbs (actions)

I compare their tracks and thumb positions.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I compare their tracks and thumb positions, their thumb positions distinguish on from off.

## Invariants

The thumb position reflects the current value. Use the [track dimensions](../checks/04-acceptance/visuals.md) for each size.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
