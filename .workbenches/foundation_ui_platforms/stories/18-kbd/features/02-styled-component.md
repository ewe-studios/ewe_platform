# Styled Kbd

## Context

The themed control shows the Kbd state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 38-kbd](../../../design/explorer-review/reference/light/38-kbd.jpg)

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

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect their boundaries, only the outlined hint has a border.

## Invariants

The border follows the outline setting.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
