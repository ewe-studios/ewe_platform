# Styled Native Menu

## Context

The themed control shows the Native Menu state with the active theme.

[Source evidence](../research/01-source.md)

[Kit capture, light 47-nativemenu](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

## Scenarios

```gherkin
Feature: Styled Native Menu

  Rule: The host marks the checked item and dims the disabled one

    Scenario: Inspect both states
      Given a supported host shows a native menu with checked and disabled items
      When I inspect both states
      Then the host marks the checked item and dims the disabled one
```

## Verbs (actions)

I inspect both states.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect both states, the host marks the checked item and dims the disabled one.

## Invariants

The host menu represents checked and disabled states separately.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
