# Highlighter — Read code without changing it

## Context

The editor knows the source language. I want to read code without changing it.

## Product goals

- Read code without changing it.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I edited a Rust keyword in the editor. I copy the edited line. The marked range follows the edit and the copy matches the updated line.

<!-- story-kit-preview-start -->
[![highlighter in the Kit gallery, 28-editor with light theme](../../design/explorer-review/reference/light/28-editor.jpg)](../../design/explorer-review/reference/light/28-editor.jpg)

highlighter in the Kit gallery, 28-editor with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

The editor knows the source language. For the gallery example, I edited a Rust keyword in the editor.

## Behaviours

- B1. When I insert the Rust keyword let, the keyword range covers the three inserted letters.
- B2. I compare the keyword with a neighboring variable. The keyword has its own style and the variable keeps its spelling.
- B3. I copy the edited line. The marked range follows the edit and the copy matches the updated line.
- B4. When I copy the line again, the source remains identical without language styling.

## Examples

### Positive example

#### Narratives

I edited a Rust keyword in the editor. I copy the edited line. The marked range follows the edit and the copy matches the updated line.

#### Activities

1. I copy the edited line.
2. Check that the marked range follows the edit and the copy matches the updated line.

### Negative example

#### Narratives

Language support is off after the first copy. When I copy the line again, the source remains identical without language styling.

#### Activities

1. Start with this condition. Language support is off after the first copy.
2. I copy the line again.
3. Check that the source remains identical without language styling.

## Entities and aggregates

The Highlighter example keeps the source text and its marked ranges together. The application supplies the initial data.

## End

The marked range follows the edit and the copy matches the updated line. For the negative example, the source remains identical without language styling.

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

This example shares `EditorStory`. Kit has no dedicated `HighlighterStory` registration. The proposed plans need owner approval before implementation.

### Related children and dependencies

[48-text](../48-text/STORY.md)
