# Styled Menu

## Context

The themed control shows the Menu state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

## Scenarios

```gherkin
Feature: Styled Menu

  Rule: The disabled row is visually distinct and cannot take activation

    Scenario: Inspect the open menu
      Given enabled actions appear beside the disabled Delete Permanently row
      When I inspect the open menu
      Then the disabled row is visually distinct and cannot take activation
```

## Verbs (actions)

I inspect the open menu.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the open menu, the disabled row is visually distinct and cannot take activation.

## Invariants

Disabled actions remain visibly distinguishable.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
