# Styled Dropdown Button

## Context

The themed control shows the Dropdown Button state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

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
