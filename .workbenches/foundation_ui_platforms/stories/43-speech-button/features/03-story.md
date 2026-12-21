# SpeechButton · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the microphone control in Speech. Distinguish the scripted example from the system recognizer.

[Related Kit page](../../42-speech/features/03-story.md) · [Page measurements](../../42-speech/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![speech button in the Kit gallery, 69-speech with light theme](../../../design/explorer-review/reference/light/69-speech.jpg)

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


### Button during a dictation session

The Kit source supplies the following states. Each hint also names the action for assistive tools.

| State | Appearance and action |
| --- | --- |
| Available and idle | The microphone offers Dictate. |
| Unavailable system recognizer | The disabled microphone shows Dictation unavailable. |
| Connecting or recording | The selected 20-pixel square shows four bars. Its hint reads Stop dictation. |
| Pointer over the capturing button | A centered stop square replaces the bars. |
| Keyboard focus during capture | The same square stays visible without a pointer over the button. |
| Waiting for final text | Loading feedback prevents another activation. Both waveform displays disappear. |
| Complete | The microphone returns. The transcript preview disappears. |

If the recognizer becomes unavailable during capture, the current session still permits Stop.
Use the [four-bar geometry](../../44-speech-indicator/features/03-story.md#four-bars-inside-the-button) for the active button.

<!-- shared-kit-end -->

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The SpeechButton example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: SpeechButton Gallery story

  Rule: The user can operate the dictation button

    Scenario: Operate the dictation button
      Given With a custom recognizer is open and idle
      When I activate its microphone twice
      Then the first activation starts capture and the second ends it
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Operate the dictation button | The first activation starts capture and the second ends it. |

## Scope

Own the example setup and observation needed to operate the dictation button. The base and themed features own reusable behavior.

## Laws

L1. An activation acts on its own recognizer.

## Invariants

I1. An active session remains stoppable.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
