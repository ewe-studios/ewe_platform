# Styled Select

## Context

The themed control shows the Select state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 60-select-page2](../../../design/explorer-review/reference/light/60-select-page2.jpg)

[Kit capture, light 60-select](../../../design/explorer-review/reference/light/60-select.jpg)

## Scenarios

```gherkin
Feature: Styled Select

  Rule: The focused row and selected row have distinct indicators

    Scenario: Move focus to English without confirming
      Given Language is open with French selected
      When I move focus to English without confirming
      Then the focused row and selected row have distinct indicators
```

## Verbs (actions)

I move focus to English without confirming.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I move focus to English without confirming, the focused row and selected row have distinct indicators.

## Invariants

A focused row may differ from the confirmed selection.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
