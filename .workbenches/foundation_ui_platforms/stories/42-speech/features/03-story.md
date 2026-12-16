# Speech · Gallery story

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Speech Gallery story

  Rule: The user can stop the custom recognizer

    Scenario: Stop the custom recognizer
      Given the custom recognizer has started and shown partial text
      When I stop the session before the sentence finishes
      Then the microphone stops and the field receives the partial phrase once
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Stop the custom recognizer | The microphone stops and the field receives the partial phrase once. |

## Scope

Cover both independent fields, scripted audio, the permitted and unavailable system states, and the error notification. The base and themed features own reusable behavior.

## Laws

L1. Capture feedback clears when its session ends.

## Invariants

I1. Stop inserts the words already spoken. Cancel and recognition failure preserve the draft.

## Kit sections and images

[Section measurements and state checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Both recognizers | A trailing Mic sits inside each draft field. The unavailable button fades. During capture, moving bars indicate voice input. Hover or keyboard focus shows Square for stop. The spinner replaces Square while the recognizer finishes. |

### Light · With a custom recognizer, System recognizer

[![Light · With a custom recognizer, System recognizer](../../../design/explorer-review/reference/light/69-speech.jpg)](../../../design/explorer-review/reference/light/69-speech.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **With a custom recognizer.** Open. Start the custom recognizer, wait for a partial transcript, and stop recording. Stop inserts the partial phrase once. The other draft stays intact. [speech_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L266-L272)
- **System recognizer.** Open. Check the unavailable state. Repeat with permission on a supported system. [speech_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L275-L281)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L259)
