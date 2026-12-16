# EditorDiff · Themed component

## Context

The themed EditorDiff presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: EditorDiff Themed component

  Rule: The user can preserve source when changing gutters

    Scenario: Preserve source when changing gutters
      Given the original and modified panes display a change
      When I change the gutter layout
      Then only the Original number column moves and the source lines stay aligned

  Rule: Order gutter columns from the text outward

    Scenario: Reverse the symbol order
      Given Facing center is checked and Icons before line numbers is clear
      When I enable Icons before line numbers
      Then Original shows text, minus and number on line 10
      And Modified shows number, plus and text on line 10

    Scenario: Restore the outer symbols
      Given both gutters are on the left and Icons before line numbers is checked
      When I clear Icons before line numbers
      Then each changed row shows its symbol, number and text from left to right
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Preserve source when changing gutters | Only the Original number column moves and the source lines stay aligned. |

## Scope

Own the appearance and accessibility needed to preserve source when changing gutters. The base contract owns value changes and effects.

## Laws

L1. Gutter layout changes leave both source values intact.

## Invariants

I1. The two source buffers remain distinct.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
