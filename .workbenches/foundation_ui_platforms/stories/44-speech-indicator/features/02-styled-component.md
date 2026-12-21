# SpeechIndicator · Themed component

## Context

The themed SpeechIndicator presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: SpeechIndicator Themed component

  Rule: The user can reflect an active capture

    Scenario: Reflect an active capture
      Given the indicator receives capture status
      When I inspect the indicator
      Then it shows listening activity and takes no keyboard focus
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Reflect an active capture | It shows listening activity and takes no keyboard focus. |

## Scope

Own the appearance and accessibility needed to reflect an active capture. The base contract owns value changes and effects.

## Laws

L1. The indicator does not add a keyboard focus stop.

## Invariants

I1. Its status comes from the button's recognizer.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
