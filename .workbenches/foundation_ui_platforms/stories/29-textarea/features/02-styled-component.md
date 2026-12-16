# Textarea · Themed component

## Context

The themed Textarea presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Textarea Themed component

  Rule: The user can keep wrapped text readable

    Scenario: Keep wrapped text readable
      Given a narrow textarea holds a long sentence
      When I open the field with wrapping enabled
      Then the sentence continues on the next display line and its value stays intact
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Keep wrapped text readable | The sentence continues on the next display line and its value stays intact. |

## Scope

Own the appearance and accessibility needed to keep wrapped text readable. The base contract owns value changes and effects.

## Laws

L1. Wrapping preserves the draft and caret offset.

## Invariants

I1. Each example has its own draft.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)


Compare the [eight section layouts](../checks/04-acceptance/visuals.md). No Wrap preserves hard breaks.
Auto Grow stops at five rows. The token editor stops at six. Check both overflow directions separately.
