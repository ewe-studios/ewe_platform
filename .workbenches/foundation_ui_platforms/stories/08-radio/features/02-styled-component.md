# Styled Radio

## Context

The themed control shows the Radio state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Styled Radio

  Rule: Standard shows both a contrasting Check inside a filled circle and a visible focus indicator

    Scenario: Inspect it beside an unchecked option
      Given the Standard radio has focus and is checked
      When I inspect it beside an unchecked option
      Then Standard shows both a contrasting Check inside a filled circle and a visible focus indicator
```

## Verbs (actions)

I inspect it beside an unchecked option.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect it beside an unchecked option, Standard shows both a contrasting Check inside a filled circle and a visible focus indicator.

## Invariants

The Check remains visible when the radio has focus.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

Use the [size and alignment table](../checks/04-acceptance/visuals.md#source-dimensions-for-both-sections).
A clear circle has no Check. Store pickup uses a muted label and faint outline.
Keep the focus outline separate from the Check. Reject a dot or a square mark.
