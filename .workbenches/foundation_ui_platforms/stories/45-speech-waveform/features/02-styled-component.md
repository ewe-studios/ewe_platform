# SpeechWaveform · Themed component

## Context

The themed SpeechWaveform presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: SpeechWaveform Themed component

  Rule: The user can draw the live signal

    Scenario: Draw the live signal
      Given the waveform receives low then high levels
      When I view the capture
      Then the higher level displays a larger amplitude than silence
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Draw the live signal | The higher level displays a larger amplitude than silence. |

## Scope

Own the appearance and accessibility needed to draw the live signal. The base contract owns value changes and effects.

## Laws

L1. The rendered height follows the signal level.

## Invariants

I1. Showing a waveform makes no text edit.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
