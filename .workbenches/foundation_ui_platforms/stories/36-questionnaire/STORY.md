# Questionnaire

## Context

I use Questionnaire to correct a rejected answer and retain earlier answers. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me correct a rejected answer and retain earlier answers.
- Keep the same outcome in Local and signed Server modes in the gallery.

## Owner's outcome

I can correct a rejected answer and retain earlier answers and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Complete flow, Validation and external errors](../../design/explorer-review/reference/light/54-questionnaire.jpg)](../../design/explorer-review/reference/light/54-questionnaire.jpg)

Light theme. Complete flow, Validation and external errors. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the Questionnaire example or its shared host in the gallery.

## Behaviours

- Retain earlier answers after correction.
- Attach an error to its question.
- Correct a submitted answer.

## Examples

### Example Retain earlier answers after correction

I fix the workspace answer and submit again. The workspace submits Team and Question prompts stays selected in Complete flow.

#### Narratives

1. Question prompts is selected and the workspace has an external error.
2. I fix the workspace answer and submit again.
3. The workspace submits Team and Question prompts stays selected in Complete flow.

#### Activities

- Retain earlier answers after correction.

### Example Attach an error to its question

I view that question. Both workspace choices have red borders and the error appears below Team.

#### Narratives

1. A server error targets the workspace question.
2. I view that question.
3. Both workspace choices have red borders and the error appears below Team.

#### Activities

- Attach an error to its question.

### Example Correct a submitted answer

I activate Fix and submit again. The workspace submits Team after the error clears and Complete flow keeps Question prompts.

#### Narratives

1. Personal has the workspace error and Complete flow has Question prompts selected.
2. I activate Fix and submit again.
3. The workspace submits Team after the error clears and Complete flow keeps Question prompts.

#### Activities

- Correct a submitted answer.

## Entities and aggregates

Answer, question identity, and external error. The gallery connects these entities in the example.

## End

I can check that the workspace submits Team after the error clears and Complete flow keeps Question prompts.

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
