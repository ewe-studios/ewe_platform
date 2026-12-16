# SpeechWaveform · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

The Speech image cannot establish a moving waveform. A recording with audio input needs separate evidence.

[Related Kit page](../../42-speech/features/03-story.md) · [Page measurements](../../42-speech/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)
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
