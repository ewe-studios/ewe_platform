# Styled Radio

## Context

The themed control shows the Radio state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 55-radio](../../../design/explorer-review/reference/light/55-radio.jpg)

## Scenarios

```gherkin
Feature: Styled Radio

  Rule: Standard shows both a selection dot and a visible focus indicator

    Scenario: Inspect it beside an unchecked option
      Given the Standard radio has focus and is checked
      When I inspect it beside an unchecked option
      Then Standard shows both a selection dot and a visible focus indicator
```

## Verbs (actions)

I inspect it beside an unchecked option.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect it beside an unchecked option, Standard shows both a selection dot and a visible focus indicator.

## Invariants

The checked dot remains visible when the radio has focus.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
