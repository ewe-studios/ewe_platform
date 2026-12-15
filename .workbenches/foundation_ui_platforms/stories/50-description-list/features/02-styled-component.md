# DescriptionList · Themed component

## Context

The themed DescriptionList presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: DescriptionList Themed component

  Rule: The user can show a wide value in stacked layout

    Scenario: Show a wide value in stacked layout
      Given the list has three columns and one wide description
      When I select stacked layout
      Then the wide description spans its available row and its label stays visible
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show a wide value in stacked layout | The wide description spans its available row and its label stays visible. |

## Scope

Own the appearance and accessibility needed to show a wide value in stacked layout. The base contract owns value changes and effects.

## Laws

L1. A wide description keeps its label when stacked.

## Invariants

I1. A separator remains distinct from term-value entries.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
