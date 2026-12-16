# OtpInput · Themed component

## Context

The themed OtpInput presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: OtpInput Themed component

  Rule: The user can track the active cell

    Scenario: Track the active cell
      Given Default has focus and contains 123 in the first triple
      When I type 4
      Then cell four shows an Asterisk and cell five shows the focus ring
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

[Section dimensions and focus states](../checks/04-acceptance/visuals.md) · [Kit visual references](../research/01-source.md#reference-images)
