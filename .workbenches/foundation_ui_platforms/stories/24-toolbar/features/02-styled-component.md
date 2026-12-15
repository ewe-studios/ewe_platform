# Styled Toolbar

## Context

The themed control shows the Toolbar state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 81-toolbar](../../../design/explorer-review/reference/light/81-toolbar.jpg)

## Scenarios

```gherkin
Feature: Styled Toolbar

  Rule: Spacing separates groups while labels remain visible

    Scenario: Inspect the row
      Given the toolbar shows Document, History and Formatting groups
      When I inspect the row
      Then spacing separates groups while labels remain visible
```

## Verbs (actions)

I inspect the row.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the row, spacing separates groups while labels remain visible.

## Invariants

Each visible group has a readable label.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
