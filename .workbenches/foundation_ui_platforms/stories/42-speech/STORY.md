# Speech

## Context

I use Speech to dictate into an editable draft. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me dictate into an editable draft.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can dictate into an editable draft and verify the result in the component gallery.

## Start

I open the Speech example or its shared host in the gallery.

## Behaviours

- Cancel partial dictation.
- Show a partial transcript while listening.
- Cancel the custom recognizer.

## Examples

### Example Cancel partial dictation

I cancel recognition. The draft still contains Plan.

#### Narratives

1. The draft contains Plan and the recognizer emits a partial result.
2. I cancel recognition.
3. The draft still contains Plan.

#### Activities

- Cancel partial dictation.

### Example Show a partial transcript while listening

I inspect the active dictation field. Add notes appears as a transcript and the draft value stays intact.

#### Narratives

1. The recognizer reports partial text Add notes.
2. I inspect the active dictation field.
3. Add notes appears as a transcript and the draft value stays intact.

#### Activities

- Show a partial transcript while listening.

### Example Cancel the custom recognizer

I cancel the session. The microphone activity stops and no final text enters the field.

#### Narratives

1. The custom recognizer has started and shown partial text.
2. I cancel the session.
3. The microphone activity stops and no final text enters the field.

#### Activities

- Cancel the custom recognizer.

## Entities and aggregates

Draft, partial transcript, final transcript, and session. The gallery connects these entities in the example.

## End

I can check that the microphone activity stops and no final text enters the field.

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

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
