# SpeechWaveform · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

The Speech image cannot establish a moving waveform. A recording with audio input needs separate evidence.

[Related Kit page](../../42-speech/features/03-story.md) · [Page measurements](../../42-speech/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Separate audio levels from text results

The level display uses one value for each 80 milliseconds of audio. Partial intervals carry over to the next audio delivery.
A burst of audio advances the display at an even rate. Word recognition can change at a different rate.
Stopping allows up to three seconds for a final recognizer response by default.

Kit sources under `crates` — `component/src/speech/level.rs`, `component/src/speech/state.rs`.

### Two simultaneous waveform displays

The Kit source defines both displays. Connecting and recording show both. Stopping removes both.
Use the primary theme color during capture. The button indicator remains a separate control.

| Location | Dimensions and motion |
| --- | --- |
| Inside the input | A 48 × 12 pixel strip ends eight pixels before the button. Two-pixel capsules have five-pixel gaps. |
| Below the input | A 24-pixel-high wave spans the field width. It starts eight pixels below the input. |

The compact strip starts empty. Newest samples enter at the right. Older samples move left.
Clip partial bars at the edge. Silence gives a two-pixel dot. A full level fills the 12-pixel height.
The larger wave meets both edges at the center line. Its crests stay within 10.08 pixels of that line.
Its outline tapers from 2.4 pixels in the middle to 0.6 pixels at the ends.
The fill below the curve fades from 16% opacity to transparent.
Reduced motion stops continuous travel and uses the latest level for the static wave shape.

The level history holds 256 readings. Map −50 to 0 decibels relative to full scale onto zero through one.
Treat levels below 0.06 as silence. Each higher reading closes 85% of the gap. Each lower reading closes 30%.
The compact display follows the audio clock independently of the [scripted words](../../42-speech/features/03-story.md#timeline-for-the-scripted-recognizer).

<!-- shared-kit-end -->

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The SpeechWaveform example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: SpeechWaveform Gallery story

  Rule: The user can compare compact and full-width waveforms

    Scenario: Compare compact and full-width waveforms
      Given the custom recognizer example shows both waveforms during capture
      When I stop capture
      Then both waveforms disappear
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare compact and full-width waveforms | Both waveforms disappear. |

## Scope

Own the example setup and observation needed to compare compact and full-width waveforms. The base and themed features own reusable behavior.

## Laws

L1. Both displays use the active session's levels.

## Invariants

I1. Showing a waveform makes no text edit.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
