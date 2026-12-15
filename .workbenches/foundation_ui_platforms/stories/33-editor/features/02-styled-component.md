# Editor · Themed component

## Context

The themed Editor presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Editor Themed component

  Rule: The user can show resized editor text

    Scenario: Show resized editor text
      Given a focused editor contains three lines
      When I apply a larger font size
      Then the text grows and the three lines retain their characters
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show resized editor text | The text grows and the three lines retain their characters. |

## Scope

Own the appearance and accessibility needed to show resized editor text. The base contract owns value changes and effects.

## Laws

L1. Font size changes the presentation of the source.

## Invariants

I1. Font changes add no text edit to undo history.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
