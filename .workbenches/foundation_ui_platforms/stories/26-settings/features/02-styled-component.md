# Styled Settings

## Context

The themed control shows the Settings state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, dark 62-settings](../../../design/explorer-review/reference/dark/62-settings.jpg)

[Kit capture, light 62-settings-page2](../../../design/explorer-review/reference/light/62-settings-page2.jpg)

[Kit capture, light 62-settings](../../../design/explorer-review/reference/light/62-settings.jpg)

## Scenarios

```gherkin
Feature: Styled Settings

  Rule: The row label and value control remain visible inside the focus treatment

    Scenario: Inspect its setting page
      Given the Auto Update row receives focus
      When I inspect its setting page
      Then the row label and value control remain visible inside the focus treatment
```

## Verbs (actions)

I inspect its setting page.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect its setting page, the row label and value control remain visible inside the focus treatment.

## Invariants

The focused row exposes its label and current value.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
