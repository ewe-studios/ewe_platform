# SpeechIndicator · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

The Speech image shows the resting input only. A recording indicator needs a separate active recording capture.

[Related Kit page](../../42-speech/features/03-story.md) · [Page measurements](../../42-speech/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Separate audio levels from text results

The level display uses one value for each 80 milliseconds of audio. Partial intervals carry over to the next audio delivery.
A burst of audio advances the display at an even rate. Word recognition can change at a different rate.
Stopping allows up to three seconds for a final recognizer response by default.

Kit sources under `crates` — `component/src/speech/level.rs`, `component/src/speech/state.rs`.

### Symbols by state

The idle microphone uses [Mic](../../../design/kit-icons/mic.svg). Capture offers a square stop mark [Square](../../../design/kit-icons/square.svg). The stopping state uses loading feedback.

Kit source under `crates/component/src` — `speech/button.rs`, `speech/indicator.rs`.

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/mic.svg" width="24" height="24" alt="Mic"> | Mic | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/square.svg" width="24" height="24" alt="Square"> | Square | 24 × 24 | 2 |

</details>

<!-- shared-kit-end -->

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The SpeechIndicator example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: SpeechIndicator Gallery story

  Rule: The user can observe the indicator inside the microphone button

    Scenario: Observe the indicator inside the microphone button
      Given the active indicator is visible during custom capture
      When I end capture
      Then the active indication clears from the button
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Observe the indicator inside the microphone button | The active indication clears from the button. |

## Scope

Own the example setup and observation needed to observe the indicator inside the microphone button. The base and themed features own reusable behavior.

## Laws

L1. The idle microphone button has no capture indicator.

## Invariants

I1. Its status comes from the button's recognizer.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
