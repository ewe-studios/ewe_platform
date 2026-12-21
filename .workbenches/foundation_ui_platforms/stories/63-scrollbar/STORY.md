# Scrollbar

## Context

I use the component explorer to learn how Scrollbar works.

## Product goals

- Reach all corners of content and see where I am.
- Make this result observable. The vertical track moves left and the horizontal track moves to the top.

## Owner's outcome

As an application user, I want to reach all corners of content and see where I am.

<!-- story-kit-preview-start -->
[![Light theme. Options and the scrollable Item list](../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../design/explorer-review/reference/light/59-scrollbar.jpg)

Light theme. Options and the scrollable Item list. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I start with Standard and BottomRight. I open Options and choose Wide from Dataset.

## Behaviours

- The last row appears and the horizontal offset stays fixed.
- Each thumb appears on its own track and represents its own offset.

## Examples

### Narratives

1. The Wide data set overflows horizontally and vertically.
2. Select TopLeft from Placement while BottomRight is active.
3. The vertical track moves left and the horizontal track moves to the top.

### Activities

- Open Options. Compare Dataset and Placement with the [twelve examples](features/03-story.md#scenarios).
- Drag to Item 99 on Wide, Item 4999 on Standard and Item 499999 on Stress.
- Compare all four corners. Keep both offsets and the dataset when the tracks move.
- Switch to Short and check that any fitting axis has no draggable thumb.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Scrollbar groups the state used in the example. Both axes overflow and the vertical thumb is at the top.

## End

The vertical track moves left and the horizontal track moves to the top.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The plans remain proposed.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

[Measured sections and visual gaps](checks/04-acceptance/visuals.md) cover the Kit page.
