# Styled Button

## Context

The themed control shows the Button state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, dark 10-button](../../../design/explorer-review/reference/dark/10-button.jpg)

[Kit capture, light 10-button-page2](../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Kit capture, light 10-button](../../../design/explorer-review/reference/light/10-button.jpg)

## Scenarios

```gherkin
Feature: Styled Button

  Rule: The shadow disappears until I release the pointer

    Scenario: Hold the pointer down on Press me
      Given the shadowed Press me example has focus
      When I hold the pointer down on Press me
      Then the shadow disappears until I release the pointer
```

## Verbs (actions)

I hold the pointer down on Press me.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I hold the pointer down on Press me, the shadow disappears until I release the pointer.

## Invariants

Pressing the example cannot remove its accessible name.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
