# Input · Themed component

## Context

The themed Input presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Input Themed component

  Rule: The user can show a formatted phone value

    Scenario: Show a formatted phone value
      Given the phone mask is active and the raw value is 4155550123
      When I view the field
      Then the displayed value is (415)-555-0123
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show a formatted phone value | The displayed value is (415)-555-0123. |

## Scope

Own the appearance and accessibility needed to show a formatted phone value. The base contract owns value changes and effects.

## Laws

L1. Raw digits retain their input order after formatting.

## Invariants

I1. Formatting preserves the raw value.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
