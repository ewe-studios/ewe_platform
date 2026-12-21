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


### Four bars inside the button

The Kit source defines these dimensions. The gallery uses a 20-pixel square.
The centered group spans 11.3 pixels. Each capsule measures 1.7 pixels across. Each gap measures 1.5 pixels.
Each bar grows equally above and below the middle. Its height ranges from 1.7 to 9.2 pixels.
Before the first sound arrives, four dots appear. The foreground color follows the button.

| Bar from left | Share of voice level | Delay behind the current level | Height with reduced motion |
| --- | ---: | ---: | ---: |
| First | 65% | 80 milliseconds | 4.7 pixels |
| Second | 100% | None | 6.95 pixels |
| Third | 85% | 40 milliseconds | 5.825 pixels |
| Fourth | 55% | 120 milliseconds | 4.325 pixels |

Between readings, each bar moves smoothly. Quiet audio adds a small staggered pulse.
The pulse fades to zero at one quarter of the maximum input level.
Reduced motion fixes the four heights. Pointer hover replaces all bars with a centered stop square.
Keyboard focus also reveals the stop square. Neither action changes the transcript.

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
