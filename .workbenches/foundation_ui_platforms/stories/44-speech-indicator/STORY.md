# SpeechIndicator

## Context

I use SpeechIndicator to read whether speech recognition is in progress. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me read whether speech recognition is in progress.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can read whether speech recognition is in progress and verify the result in the component gallery.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

I open the SpeechIndicator example or its shared host in the gallery.

## Behaviours

- Publish capture status.
- Reflect an active capture.
- Observe the indicator inside the microphone button.

## Examples

### Example Publish capture status

I signal capture started. The status changes to capturing.

#### Narratives

1. The recognizer is ready.
2. I signal capture started.
3. The status changes to capturing.

#### Activities

- Publish capture status.

### Example Reflect an active capture

I inspect the indicator. It shows listening activity and takes no keyboard focus.

#### Narratives

1. The indicator receives capture status.
2. I inspect the indicator.
3. It shows listening activity and takes no keyboard focus.

#### Activities

- Reflect an active capture.

### Example Observe the indicator inside the microphone button

I end capture. The active indication clears from the button.

#### Narratives

1. the active indicator is visible during custom capture.
2. I end capture.
3. The active indication clears from the button.

#### Activities

- Observe the indicator inside the microphone button.

## Entities and aggregates

Level samples, status indicator, and owning button. The gallery connects these entities in the example.

## End

I can check that the active indication clears from the button.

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
