# Attachment — Compare fixed samples and retry a failed upload

## Context

I compare upload states before I choose an action. The gallery keeps the examples available after each action.

## Product goals

- Distinguish a network failure from a size rejection.
- Compare the same five sections in Local and signed Server modes.

## Owner's outcome

I retry the failed photo and read “Retrying photo.png…”. All eight Composer samples keep their state and order.

<!-- story-kit-preview-start -->
[![Light theme. Composer, Lifecycle, Preview card, Sizes](../../design/explorer-review/reference/light/05-attachment.jpg)](../../design/explorer-review/reference/light/05-attachment.jpg)

Light theme. Composer, Lifecycle, Preview card, Sizes. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Attachment in the English component gallery.

## Behaviours

- B1. I inspect Composer. Only the failed network examples offer Retry.
- B2. I compare the two 62% uploads with the unknown duration in Lifecycle.
- B3. I choose Open or the preview surface. Each action gives its own feedback once.
- B4. I compare the four sizes and the custom file above the play tile.

## Examples

### Positive example

#### Narratives

I retry the failed statement. I can still compare it with the completed statement.

#### Activities

1. Scroll to the third Q3 statement.pdf chip.
2. Choose Retry. Read “Retrying Q3 statement.pdf…”.
3. Check that the chip still shows Upload failed.

### Negative example

#### Narratives

I cannot retry an oversized image. Remove demonstrates the control and keeps each fixed sample.

#### Activities

1. Hover over the fourth image. Read “Image exceeds 20 MB limit · Remove to send”.
2. Check that Retry is absent.
3. Hover over the first image and choose Remove. Verify eight unchanged samples and no retry feedback.

## Entities and aggregates

Composer groups four images and four files. Lifecycle, Preview card, Sizes and Custom style show separate examples.
The base feature also covers the application draft. Only the application removes a file and ignores a late completion.

## End

I can repeat each example without resetting a draft.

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
