# Calendar · Themed component

## Context

The themed Calendar presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Calendar Themed component

  Rule: The user can show the accepted date in its month

    Scenario: Show the accepted date in its month
      Given a two-month calendar shows February and March
      When I select 4 March
      Then only 4 March uses the selected style
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show the accepted date in its month | Only 4 March uses the selected style. |

## Scope

Own the appearance and accessibility needed to show the accepted date in its month. The base contract owns value changes and effects.

## Laws

L1. The selected marker belongs to the date it identifies.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
