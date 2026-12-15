# Styled Combobox

## Context

The themed control shows the Combobox state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 18-combobox-page2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Kit capture, light 18-combobox](../../../design/explorer-review/reference/light/18-combobox.jpg)

## Scenarios

```gherkin
Feature: Styled Combobox

  Rule: The chip remains readable and the result has a visible focus treatment

    Scenario: Move focus to a visible result
      Given the framework chooser contains a selected chip and an open list
      When I move focus to a visible result
      Then the chip remains readable and the result has a visible focus treatment
```

## Verbs (actions)

I move focus to a visible result.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I move focus to a visible result, the chip remains readable and the result has a visible focus treatment.

## Invariants

A selected chip stays distinct from a focused result.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
