# Speech · Themed component

## Context

The themed Speech presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. With a custom recognizer, System recognizer](../../../design/explorer-review/reference/light/69-speech.jpg)](../../../design/explorer-review/reference/light/69-speech.jpg)

Light theme. With a custom recognizer, System recognizer. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Speech Themed component

  Rule: The user can show a partial transcript while listening

    Scenario: Show a partial transcript while listening
      Given the recognizer reports partial text Add notes
      When I inspect the active dictation field
      Then Add notes appears as a transcript and the draft value stays intact
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show a partial transcript while listening | Add notes appears as a transcript and the draft value stays intact. |

## Scope

Own the appearance and accessibility needed to show a partial transcript while listening. The base contract owns value changes and effects.

## Laws

L1. A partial transcript stays separate from editable text.

## Invariants

I1. Cancel preserves the draft.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

Check [both waveforms and the microphone states](../checks/04-acceptance/visuals.md). Keep the disabled system microphone visible and the field editable.
