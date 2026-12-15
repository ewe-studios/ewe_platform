# Styled Switch

## Context

The themed control shows the Switch state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, dark 73-switch](../../../design/explorer-review/reference/dark/73-switch.jpg)

[Kit capture, light 73-switch](../../../design/explorer-review/reference/light/73-switch.jpg)

## Scenarios

```gherkin
Feature: Styled Switch

  Rule: Their thumb positions distinguish on from off

    Scenario: Compare their tracks and thumb positions
      Given an on switch and an off switch are visible
      When I compare their tracks and thumb positions
      Then their thumb positions distinguish on from off
```

## Verbs (actions)

I compare their tracks and thumb positions.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I compare their tracks and thumb positions, their thumb positions distinguish on from off.

## Invariants

The thumb position reflects the current value.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
