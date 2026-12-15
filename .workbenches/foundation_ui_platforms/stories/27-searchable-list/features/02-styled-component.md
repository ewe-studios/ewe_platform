# Styled Searchable List

## Context

The themed control shows the Searchable List state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 18-combobox-page2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Kit capture, light 18-combobox](../../../design/explorer-review/reference/light/18-combobox.jpg)

## Scenarios

```gherkin
Feature: Styled Searchable List

  Rule: The group label and focused result remain readable

    Scenario: Inspect the filtered list
      Given a result group contains the focused Rust row
      When I inspect the filtered list
      Then the group label and focused result remain readable
```

## Verbs (actions)

I inspect the filtered list.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the filtered list, the group label and focused result remain readable.

## Invariants

A result stays associated with its displayed group.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
