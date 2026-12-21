# SpeechButton · Themed component

## Context

The themed SpeechButton presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![speech button in the Kit gallery, 69-speech with light theme](../../../design/explorer-review/reference/light/69-speech.jpg)](../../../design/explorer-review/reference/light/69-speech.jpg)

speech button in the Kit gallery, 69-speech with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: SpeechButton Themed component

  Rule: The user can show capture state on the microphone action

    Scenario: Show capture state on the microphone action
      Given the recognizer has moved from idle to capture
      When I inspect the button
      Then the microphone action shows its active state and exposes a stop label
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show capture state on the microphone action | The microphone action shows its active state and exposes a stop label. |

## Scope

Own the appearance and accessibility needed to show capture state on the microphone action. The base contract owns value changes and effects.

## Laws

L1. The button label describes the available action.

## Invariants

I1. An active session remains stoppable.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
