# Styled Command

## Context

The themed control shows the Command state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 19-command-page2](../../../design/explorer-review/reference/light/19-command-page2.jpg)

[Kit capture, light 19-command](../../../design/explorer-review/reference/light/19-command.jpg)

## Scenarios

```gherkin
Feature: Styled Command

  Rule: Calendar shows visible focus and Calculator shows the disabled treatment

    Scenario: Focus Calendar
      Given the command list shows Calendar and disabled Calculator
      When I focus Calendar
      Then Calendar shows visible focus and Calculator shows the disabled treatment
```

## Verbs (actions)

I focus Calendar.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I focus Calendar, Calendar shows visible focus and Calculator shows the disabled treatment.

## Invariants

Disabled, focused and ordinary results have distinct treatments.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
