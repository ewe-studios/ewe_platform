# Styled Stepper

## Context

The themed control shows the Stepper state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 72-stepper](../../../design/explorer-review/reference/light/72-stepper.jpg)

## Scenarios

```gherkin
Feature: Styled Stepper

  Rule: The completed marker differs from the current marker

    Scenario: Examine their markers
      Given the first step is complete and the second is active
      When I examine their markers
      Then the completed marker differs from the current marker
```

## Verbs (actions)

I examine their markers.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I examine their markers, the completed marker differs from the current marker.

## Invariants

Completed and current markers stay distinguishable.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
