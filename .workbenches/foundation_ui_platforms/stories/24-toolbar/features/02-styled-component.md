# Styled Toolbar

## Context

The themed control shows the Toolbar state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Styled Toolbar

  Rule: Three dividers separate four blocks

    Scenario: Inspect the row
      Given the toolbar shows Document, History and Formatting groups
      When I inspect the row
      Then three vertical lines separate the groups and font picker without visible group names
```

## Verbs (actions)

I inspect the row.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the row, three vertical lines separate the groups and font picker without visible group names.

## Invariants

Document, History and Formatting are accessible names. The visible formatting labels are B, I and U.
Both rows inherit one size and disabled state. See [the measurements](../checks/04-acceptance/visuals.md).

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
