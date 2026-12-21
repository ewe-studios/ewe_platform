# Speech · Gallery story

## Context

The Kit registers [SpeechStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) for Speech. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Speech

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/speech_story.rs`.

Page title — **Speech**

Page description — “Dictate text through the system recognizer or your own.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| With a custom recognizer | A recognizer defined in this story types a scripted sentence while it receives audio. |
| System recognizer | Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/mic.svg" width="24" height="24" alt="Mic"> | Mic | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/square.svg" width="24" height="24" alt="Square"> | Square | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/69-speech.jpg](../../../design/explorer-review/reference/light/69-speech.jpg) | 1141 × 1399 | 203, 268, 356, 421 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 69-speech](../../../design/explorer-review/reference/light/69-speech.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Speech | 272 | 61 | 81 | 22 |
| Dictate text through the system recognizer or your own. | 272 | 100 | 401 | 15 |
| With a custom recognizer | 272 | 156 | 184 | 15 |
| System recognizer | 272 | 309 | 134 | 15 |

</details>

### Extend a single partial phrase

The custom recognizer uses the script “Speech input turns what you say into text.” then “Any recognizer plugs in through one trait.”
The system recognizer depends on device support. The script applies only to the custom example.

[See the scenarios for Partial speech results extend the active phrase](#scenario-reference-1).

### Open Speech from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/69-speech.jpg)

The desktop sidebar places **Speech** at position 69, counting Introduction as the first page.
Searching for `speech` leaves only **Speech**. Keep the heading and status name equal to the selected row.

### Separate audio levels from text results

The level display uses one value for each 80 milliseconds of audio. Partial intervals carry over to the next audio delivery.
A burst of audio advances the display at an even rate. Word recognition can change at a different rate.
Stopping allows up to three seconds for a final recognizer response by default.

Kit sources under `crates` — `component/src/speech/level.rs`, `component/src/speech/state.rs`.

### Symbols by state

The idle microphone uses [Mic](../../../design/kit-icons/mic.svg). Capture offers a square stop mark [Square](../../../design/kit-icons/square.svg). The stopping state uses loading feedback.

Kit source under `crates/component/src` — `speech/button.rs`, `speech/indicator.rs`.

### Live Kit observation on Mac

Both fields show “Type or dictate”. The first offers Dictate. The second shows a disabled “Dictation unavailable” action.
This observation covers the idle state. It does not establish audio capture.


### Timeline for the scripted recognizer

These expectations come from the Kit source. The resting screenshot shows neither microphone input nor motion.
Open the [button](../../43-speech-button/features/03-story.md), [indicator](../../44-speech-indicator/features/03-story.md) and [waveform](../../45-speech-waveform/features/03-story.md) examples for their proportions.

The custom recognizer advances one word per 4800 audio samples at 16000 samples per second.
Use received audio time. A delayed delivery can advance several words together.
The first phrase contains eight words. The second contains seven. A single space separates the phrases.

| Audio time | Transcript |
| --- | --- |
| 300 milliseconds | Speech |
| 900 milliseconds | Speech input turns |
| 2400 milliseconds | Speech input turns what you say into text. |
| 2700 milliseconds | Speech input turns what you say into text. Any |
| 4500 milliseconds | Speech input turns what you say into text. Any recognizer plugs in through one trait. |

The preview sits below the waveform in small muted text while the session remains active.
Only a nonempty final result inserts text in the associated field. An error produces an error notification.
On the web, the scripted recognizer receives generated sound every 100 milliseconds. The system example uses its own availability.

[See the scenarios for Speech recognition preserves the phrase when stopped early](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Speech in the component gallery

  Rule: With a custom recognizer and System recognizer occupy separate examples

    Scenario: Open Speech
      Given I have the component gallery open
      When I open Speech
      Then With a custom recognizer and System recognizer occupy separate examples
      And the empty editable field invites Type or dictate

  Rule: The interim words grow into “Speech input turns what you say into text.” without repeating the partial phrase

    Scenario: Start dictation
      Given the custom example contains no text
      When I start dictation
      Then the interim words grow into “Speech input turns what you say into text.” without repeating the partial phrase

  Rule: “Any recognizer plugs in through one trait.” follows the first sentence in the temporary transcript

    Scenario: Continue listening
      Given the first phrase is complete and the field is empty
      When I continue listening
      Then “Any recognizer plugs in through one trait.” follows the first sentence in the temporary transcript
      And the editable field stays empty until I stop listening

  Rule: Stop listening. The field contains “Speech input” exactly once and stays editable

    Scenario: Stop listening
      Given the custom example shows “Speech input” below an empty field
      When I stop listening before the next word
      Then the field contains “Speech input” exactly once and stays editable
      And the partial result and both waveforms disappear
      And no remaining words enter the field

  Rule: Stop before any words appear. The field still contains only “Plan”

    Scenario: Stop before any words appear
      Given the custom recognizer is listening and the field contains “Plan”
      When I stop listening before any words appear
      Then the field still contains only “Plan”

  Rule: Neither field changes and no recording starts

    Scenario: Try the unavailable system recognizer
      Given system recognition is unavailable and both fields contain different drafts
      When I try the disabled system microphone
      Then neither field changes and no recording starts

  Rule: An error notification reads “speech recognition failed: Microphone unavailable”

    Scenario: Receive a recognition error
      Given the custom example is listening and the field contains “Plan”
      When the recognizer reports “Microphone unavailable”
      Then an error notification reads “speech recognition failed: Microphone unavailable”
      And the draft still reads “Plan”

  Rule: The system field reads “Add notes” and the custom field still reads “Plan”

    Scenario: Dictate a short phrase
      Given the permitted system recognizer is listening beside the custom draft “Plan”
      When I finish dictating “Add notes”
      Then the system field reads “Add notes” and the custom field still reads “Plan”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Dictate text through the system recognizer or your own. |
        | With a custom recognizer | A recognizer defined in this story types a scripted sentence while it receives audio. |
        | System recognizer | Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled. |

  Rule: Words appear below the field with a large waveform and the draft keeps its prior content

    Scenario: Read the partial result before the sentence finishes
      Given the custom recognizer is listening
      When I read the partial result before the sentence finishes
      Then words appear below the field with a large waveform and the draft keeps its prior content
      And a smaller waveform appears next to the stop button

  Rule: Inspect the final transcript. The field reads “Speech input turns what you say into text.”

    Scenario: Inspect the final transcript
      Given the first sentence appears below an empty field
      When I stop listening before the second sentence starts
      Then the field reads “Speech input turns what you say into text.”
      And the temporary transcript disappears
```

<!-- gallery-cases-end -->

```gherkin
Feature: Speech Gallery story

  Rule: The user can stop the custom recognizer

    Scenario: Stop the custom recognizer
      Given the custom recognizer has started and shown partial text
      When I stop the session before the sentence finishes
      Then the microphone stops and the field receives the partial phrase once
```

<a id="scenario-reference-1"></a>

### Kit reference – Partial speech results extend the active phrase

```gherkin
Rule: Partial speech results extend the active phrase
Scenario: Extend a single partial phrase
  Given the custom recognizer shows a partial first sentence
  When the next word arrives
  Then the partial sentence grows by one word
  And earlier words appear only once
```

<a id="scenario-reference-2"></a>

### Kit reference – Speech recognition preserves the phrase when stopped early

```gherkin
Rule: Speech recognition preserves the phrase when stopped early
Scenario: Finish partway through the first phrase
  Given the empty custom field has received 14400 samples
  And the transcript reads "Speech input turns"
  When I stop before another word arrives
  Then the custom field contains "Speech input turns" once
  And the system field retains its previous text
  And both waveform displays disappear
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L259)
