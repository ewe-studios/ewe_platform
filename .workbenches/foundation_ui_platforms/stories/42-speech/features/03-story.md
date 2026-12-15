# Speech · Gallery story

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Speech Gallery story

  Rule: The user can cancel the custom recognizer

    Scenario: Cancel the custom recognizer
      Given the custom recognizer has started and shown partial text
      When I cancel the session
      Then the microphone activity stops and no final text enters the field
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Cancel the custom recognizer | The microphone activity stops and no final text enters the field. |

## Scope

Own the example setup and observation needed to cancel the custom recognizer. The base and themed features own reusable behavior.

## Laws

L1. Capture feedback clears when its session ends.

## Invariants

I1. Cancel preserves the draft.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **With a custom recognizer.** Open. Start the custom recognizer, wait for a partial transcript, and cancel. The draft stays intact. [speech_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L266-L272)
- **System recognizer.** Open. Check the unavailable state or complete a dictation on a supported system. [speech_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L275-L281)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L259)
