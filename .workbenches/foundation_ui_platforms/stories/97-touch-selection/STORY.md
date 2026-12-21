# TouchSelection — Adjust text selection by touch

## Context

I select a word with a long press. I want to adjust text selection by touch.

## Product goals

- Adjust text selection by touch.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

I select a word with a long press. For the gallery example, I selected two words in the input by touch.

## Behaviours

- B1. When I drag the trailing handle to include the next word, the selected range includes both words.
- B2. I scroll the leading end outside the visible area. Only the trailing handle remains visible and the selected range stays intact.
- B3. I choose Copy. The clipboard receives the final two words once.
- B4. When I scroll one handle out of view without dragging it, the range does not shrink.

## Examples

### Positive example

#### Narratives

I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once.

#### Activities

1. I choose Copy.
2. Check that the clipboard receives the final two words once.

### Negative example

#### Narratives

I select two words by touch. When I scroll one handle out of view without dragging it, the range does not shrink.

#### Activities

1. Start with this condition. I select two words by touch.
2. I scroll one handle out of view without dragging it.
3. Check that the range does not shrink.

## Entities and aggregates

The TouchSelection example keeps the selected range and its visible handles together. The application supplies the initial data.

## End

The clipboard receives the final two words once. For the negative example, the range does not shrink.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/03-forms.md#input)

This example shares `InputStory`. Kit has no dedicated `TouchSelectionStory` registration. The proposed plans need owner approval before implementation.

### Related children and dependencies

[46-clipboard](../46-clipboard/STORY.md)
