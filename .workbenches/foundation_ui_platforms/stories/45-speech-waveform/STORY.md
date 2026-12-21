# SpeechWaveform

## Context

I use SpeechWaveform to see microphone activity during dictation. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me see microphone activity during dictation.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can see microphone activity during dictation and verify the result in the component gallery.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

I open the SpeechWaveform example or its shared host in the gallery.

## Behaviours

- Derive signal levels from samples.
- Draw the live signal.
- Compare compact and full-width waveforms.

## Examples

### Example Derive signal levels from samples

I read the resulting levels. The second level is higher than the first.

#### Narratives

1. A capture delivers silence and then nonzero samples.
2. I read the resulting levels.
3. The second level is higher than the first.

#### Activities

- Derive signal levels from samples.

### Example Draw the live signal

I view the capture. The higher level displays a larger amplitude than silence.

#### Narratives

1. The waveform receives low then high levels.
2. I view the capture.
3. The higher level displays a larger amplitude than silence.

#### Activities

- Draw the live signal.

### Example Compare compact and full-width waveforms

I stop capture. Both waveforms disappear.

#### Narratives

1. The custom recognizer example shows both waveforms during capture.
2. I stop capture.
3. Both waveforms disappear.

#### Activities

- Compare compact and full-width waveforms.

## Entities and aggregates

Sample, signal level, and waveform. The gallery connects these entities in the example.

## End

I can check that both waveforms disappear.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check that the numbered story has all required records. |

- [Base behavior](features/01-base.md) and its [proposed plan](plans/01-base.md).
- [Themed component](features/02-styled-component.md) and its [proposed plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and its [proposed plan](plans/03-story.md).
- [Source evidence and reference images](research/01-source.md).

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The base feature owns observed state and effects. The themed feature owns presentation. The gallery feature owns the example and its acceptance check.
