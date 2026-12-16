# Attachment — Remove a failed upload safely

## Context

Photo.png has a network error in my draft. I want to remove a failed upload safely.

## Product goals

- Remove a failed upload safely.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Photo.png is retrying in Composer after a network error. I remove it before completion. The file leaves the draft and the text stays editable.

## Start

Photo.png has a network error in my draft. For the gallery example, photo.png is retrying in Composer after a network error.

## Behaviours

- B1. When I retry the file, one attempt starts for the existing file.
- B2. I compare the failed tile with an upload at 62 percent. The failed tile offers Retry and the active tile shows 62 percent.
- B3. I remove it before completion. The file leaves the draft and the text stays editable.
- B4. When the removed file reports success late, the file stays absent and no success announcement occurs.

## Examples

### Positive example

#### Narratives

Photo.png is retrying in Composer after a network error. I remove it before completion. The file leaves the draft and the text stays editable.

#### Activities

1. I remove it before completion.
2. Check that the file leaves the draft and the text stays editable.

### Negative example

#### Narratives

I remove the file during retry. When the removed file reports success late, the file stays absent and no success announcement occurs.

#### Activities

1. Start with this condition. I remove the file during retry.
2. The removed file reports success late.
3. Check that the file stays absent and no success announcement occurs.

## Entities and aggregates

The Attachment example keeps the draft file and its current upload attempt together. The application supplies the initial data.

## End

The file leaves the draft and the text stays editable. For the negative example, the file stays absent and no success announcement occurs.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#attachment)

Kit registers `AttachmentStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[86-progress](../86-progress/STORY.md) · [91-tooltip](../91-tooltip/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
