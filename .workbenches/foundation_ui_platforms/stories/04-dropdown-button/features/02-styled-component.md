# Styled Dropdown Button

## Context

The themed control shows the Dropdown Button state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Last action, Basic split, Inner button options, Inherited styling](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Light theme. Last action, Basic split, Inner button options, Inherited styling. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Dropdown Button

  Rule: The primary label and the arrow remain visually distinct

    Scenario: Focus its trigger with the keyboard
      Given the Export split button is visible
      When I focus its trigger with the keyboard
      Then the primary label and the arrow remain visually distinct
```

## Verbs (actions)

I focus its trigger with the keyboard.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I focus its trigger with the keyboard, the primary label and the arrow remain visually distinct.

## Invariants

The trigger remains distinct from the primary surface even when both share a border.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

## Split appearance

Use the [Kit dimensions and image anchors](../checks/04-acceptance/visuals.md).
Keep the trigger square and aligned with the primary action.
The Small ghost pair shares hover paint. The outline pair shares a single seam.
Selected applies to both halves. Loading adds one indicator to the primary action only.
