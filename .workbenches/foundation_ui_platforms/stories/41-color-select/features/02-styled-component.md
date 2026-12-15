# ColorSelect · Themed component

## Context

The themed ColorSelect presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: ColorSelect Themed component

  Rule: The user can replace the placeholder with a value

    Scenario: Replace the placeholder with a value
      Given the empty field says Pick a color
      When I choose blue
      Then the field shows the blue swatch and the placeholder is absent
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Replace the placeholder with a value | The field shows the blue swatch and the placeholder is absent. |

## Scope

Own the appearance and accessibility needed to replace the placeholder with a value. The base contract owns value changes and effects.

## Laws

L1. An empty field shows its placeholder.

## Invariants

I1. A chosen value belongs to its own field.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
