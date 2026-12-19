# SpeechWaveform · Base behavior

## Context

The headless contract lets a caller see microphone activity during dictation. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: SpeechWaveform Base behavior

  Rule: The user can derive signal levels from samples

    Scenario: Derive signal levels from samples
      Given a capture delivers silence and then nonzero samples
      When I read the resulting levels
      Then the second level is higher than the first
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Derive signal levels from samples | The second level is higher than the first. |

## Scope

Own the state and emitted effects needed to derive signal levels from samples. The themed component owns drawing and focus appearance.

## Laws

L1. Silence produces a lower level than the selected test signal.

## Invariants

I1. Showing a waveform makes no text edit.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
