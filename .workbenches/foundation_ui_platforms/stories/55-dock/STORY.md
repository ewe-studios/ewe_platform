# Dock

## Context

I use the component explorer to learn how Dock works.

## Product goals

- Arrange workspace panels and restore a known layout.
- Make this result observable. Preview returns to its saved position.

## Owner's outcome

As an application user, I want to arrange workspace panels and restore a known layout.

<!-- story-kit-preview-start -->
[![Light theme. Save layout and Options, Explorer and Search, Editor, Preview, Outline, Terminal and Problems](../../design/explorer-review/reference/light/25-dock.jpg)](../../design/explorer-review/reference/light/25-dock.jpg)

Light theme. Save layout and Options, Explorer and Search, Editor, Preview, Outline, Terminal and Problems. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Dock. Explorer and Search share the left side. Outline occupies the right side.
Editor and Preview sit above Terminal and Problems. Restore layout starts disabled.

## Behaviours

- Preview returns beside Editor.
- The content retracts and the bottom tab strip stays available.

## Examples

### Narratives

1. Resize the split. Select Search and Problems. Save the layout.
2. Select Explorer and Terminal. Drag Preview into Editor.
3. Choose Restore layout.
4. Preview returns to its saved position. Search and Problems become active again.

### Activities

- Move Explorer into Editor. Drop Explorer at its right edge to split the group.
- Collapse Outline and reopen it. Compare the five independent Options marks.
- Lock the layout before attempting to move a pane.

## Entities and aggregates

- Seven panels share five groups. Each group shows one active body when expanded.
- Dock groups the state used in the example. The saved layout has Preview beside Editor and the current layout has Preview elsewhere.

## End

Preview returns to its saved position.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The revised checks do not authorize product changes.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
