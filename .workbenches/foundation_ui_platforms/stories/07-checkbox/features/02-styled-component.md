# Styled Checkbox

## Context

The themed control shows the Checkbox state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, dark 14-checkbox](../../../design/explorer-review/reference/dark/14-checkbox.jpg)

[Kit capture, light 14-checkbox](../../../design/explorer-review/reference/light/14-checkbox.jpg)

## Scenarios

```gherkin
Feature: Styled Checkbox

  Rule: It shows a mixed mark distinct from the check mark

    Scenario: Inspect the All files indicator
      Given only one file is selected
      When I inspect the All files indicator
      Then it shows a mixed mark distinct from the check mark
```

## Verbs (actions)

I inspect the All files indicator.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the All files indicator, it shows a mixed mark distinct from the check mark.

## Invariants

The mixed mark differs from the checked mark.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
