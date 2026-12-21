# History — Return to a previous entry

## Context

I have returned to A after visiting B. I want to return to a previous entry.

## Product goals

- Return to a previous entry.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I have undone two grouped editor changes. I choose Redo. Both changes return in their original order.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

I have returned to A after visiting B. For the gallery example, I have undone two grouped editor changes.

## Behaviours

- B1. When I open C, C becomes current and Forward becomes unavailable.
- B2. I inspect the navigation controls on the new branch. Back is available and Forward appears disabled.
- B3. I choose Redo. Both changes return in their original order.
- B4. When I make a new edit after undo, Redo cannot restore the abandoned changes.

## Examples

### Positive example

#### Narratives

I have undone two grouped editor changes. I choose Redo. Both changes return in their original order.

#### Activities

1. I choose Redo.
2. Check that both changes return in their original order.

### Negative example

#### Narratives

I undo two grouped changes. When I make a new edit after undo, Redo cannot restore the abandoned changes.

#### Activities

1. Start with this condition. I undo two grouped changes.
2. I make a new edit after undo.
3. Check that Redo cannot restore the abandoned changes.

## Entities and aggregates

The History example keeps the current entry and its remaining history together. The application supplies the initial data.

## End

Both changes return in their original order. For the negative example, Redo cannot restore the abandoned changes.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#editor)

This example shares `EditorStory`. Kit has no dedicated `HistoryStory` registration. The proposed plans need owner approval before implementation.

### Related children and dependencies

[02-button](../02-button/STORY.md)
