# SpeechButton

## Context

I use SpeechButton to start and stop microphone capture with a named control. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me start and stop microphone capture with a named control.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can start and stop microphone capture with a named control and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![speech button in the Kit gallery, 69-speech with light theme](../../design/explorer-review/reference/light/69-speech.jpg)](../../design/explorer-review/reference/light/69-speech.jpg)

speech button in the Kit gallery, 69-speech with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the SpeechButton example or its shared host in the gallery.

## Behaviours

- Dispatch a capture request.
- Show capture state on the microphone action.
- Operate the dictation button.

## Examples

### Example Dispatch a capture request

I activate the microphone action. The recognizer receives one start request.

#### Narratives

1. An available recognizer is idle.
2. I activate the microphone action.
3. The recognizer receives one start request.

#### Activities

- Dispatch a capture request.

### Example Show capture state on the microphone action

I inspect the button. The microphone action shows its active state and exposes a stop label.

#### Narratives

1. The recognizer has moved from idle to capture.
2. I inspect the button.
3. The microphone action shows its active state and exposes a stop label.

#### Activities

- Show capture state on the microphone action.

### Example Operate the dictation button

I activate its microphone twice. The first activation starts capture and the second ends it.

#### Narratives

1. With a custom recognizer is open and idle.
2. I activate its microphone twice.
3. The first activation starts capture and the second ends it.

#### Activities

- Operate the dictation button.

## Entities and aggregates

Microphone action, accessible label, and capture state. The gallery connects these entities in the example.

## End

I can check that the first activation starts capture and the second ends it.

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
