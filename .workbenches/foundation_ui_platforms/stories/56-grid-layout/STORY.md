# GridLayout

## Context

I use the component explorer to learn how GridLayout works.

## Product goals

- Arrange dashboard cards within a grid.
- Restore seven Dashboard tiles without changing the four Drag Handle tiles.

## Owner's outcome

As an application user, I want to arrange dashboard cards within a grid.

<!-- story-kit-preview-start -->
[![Light theme. Dashboard, Drag Handle](../../design/explorer-review/reference/light/31-gridlayout.jpg)](../../design/explorer-review/reference/light/31-gridlayout.jpg)

Light theme. Dashboard, Drag Handle. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Dashboard with Vertical and Editable active. Prevent collision and One column are off.

## Behaviours

- Prevent collision keeps Orders out of Visitors. Notes stays pinned.
- One column shows a read-only copy in reading order. Turning it off restores the stored layout.

## Examples

### Narratives

1. I open Dashboard with Vertical and Editable active. Prevent collision and One column are off.
2. Choose Free. Shrink Revenue and move Orders below the last row.
3. Choose Reset layout.
4. The original bounds return. The report reads “Selected: orders”.

### Activities

- Compare pointer moves and corner resizing with Arrow and Shift plus Arrow.
- Drag the lower Orders header and body separately. Only its header moves the tile.
- Turning Editable off prevents the same drag from moving the card.

## Entities and aggregates

- Dashboard reports all seven areas after a change. A selection alone shows the selected name before the first change.
- Drag Handle owns a separate six-column layout. Dashboard uses twelve columns.

## End

The original card bounds return.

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
