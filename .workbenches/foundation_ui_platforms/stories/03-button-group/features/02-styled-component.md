# Styled Button Group

## Context

The themed control shows the Button Group state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, dark 10-button](../../../design/explorer-review/reference/dark/10-button.jpg)

[Kit capture, light 10-button-page2](../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Kit capture, light 10-button](../../../design/explorer-review/reference/light/10-button.jpg)

## Scenarios

```gherkin
Feature: Styled Button Group

  Rule: Only the outside ends have rounded corners

    Scenario: Inspect its outside and inside edges
      Given a horizontal Button Group contains three adjacent buttons
      When I inspect its outside and inside edges
      Then only the outside ends have rounded corners
```

## Verbs (actions)

I inspect its outside and inside edges.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect its outside and inside edges, only the outside ends have rounded corners.

## Invariants

The group preserves each child's label when it joins their borders.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
