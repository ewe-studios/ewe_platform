# OtpInput · Themed component

## Context

The themed OtpInput presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: OtpInput Themed component

  Rule: The user can track the active cell

    Scenario: Track the active cell
      Given the first three cells of a grouped code are full
      When I enter one more digit
      Then the first cell after the gap fills and focus advances to the next cell
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Track the active cell | The first cell after the gap fills and focus advances to the next cell. |

## Scope

Own the appearance and accessibility needed to track the active cell. The base contract owns value changes and effects.

## Laws

L1. The active cell corresponds to the insertion position.

## Invariants

I1. Group gaps never enter the code buffer.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
