# InputGroup · Themed component

## Context

The themed InputGroup presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: InputGroup Themed component

  Rule: The user can keep actions distinct

    Scenario: Keep actions distinct
      Given the address and Select all button share one frame
      When I move focus from the field to the button
      Then only the button shows action focus
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Keep actions distinct | Only the button shows action focus. |

## Scope

Own the appearance and accessibility needed to keep actions distinct. The base contract owns value changes and effects.

## Laws

L1. A focused child retains its own accessible name.

## Invariants

I1. Selecting the address preserves its characters.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
