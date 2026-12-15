# Styled Rating

## Context

The themed control shows the Rating state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 56-rating](../../../design/explorer-review/reference/light/56-rating.jpg)

## Scenarios

```gherkin
Feature: Styled Rating

  Rule: Four stars show the selected treatment and the fifth shows the clear treatment

    Scenario: Inspect each star
      Given the editable rating is four of five
      When I inspect each star
      Then four stars show the selected treatment and the fifth shows the clear treatment
```

## Verbs (actions)

I inspect each star.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect each star, four stars show the selected treatment and the fifth shows the clear treatment.

## Invariants

Selected stars correspond to the displayed rating.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
