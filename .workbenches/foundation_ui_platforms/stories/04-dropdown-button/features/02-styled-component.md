# Styled Dropdown Button

## Context

The themed control shows the Dropdown Button state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 26-dropdownbutton](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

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
