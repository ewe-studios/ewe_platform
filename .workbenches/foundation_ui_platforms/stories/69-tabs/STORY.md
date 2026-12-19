# Tabs

## Context

I use the component explorer to learn how Tabs works.

## Product goals

- Switch between views and keep unavailable views inactive.
- Make this result observable. The selected indicator moves to Documents.

## Owner's outcome

As an application user, I want to switch between views and keep unavailable views inactive.

<!-- story-kit-preview-start -->
[![Light theme. Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)](../../design/explorer-review/reference/light/75-tabs.jpg)](../../design/explorer-review/reference/light/75-tabs.jpg)

Light theme. Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Account is selected in the Tabs example.

## Behaviours

- Account stays selected when I try disabled Profile.
- Seven rows share a position. Dynamic Tabs keeps its own order and selection.
- I can change size, cap widths and enable More on the first six rows.
- I can add, remove, reorder and close dynamic tabs without removing the final tab.
- The underline moves to Documents.

## Examples

### Narratives

1. Account is selected in the Tabs example.
2. Activate Documents.
3. The selected indicator moves to Documents.

### Activities

- Check the main interaction from the explorer.
- Add a tab in Dynamic Tabs and confirm existing tabs keep their order.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Tabs, Pill and Outline disable Profile. Underline, Folder and Filling Space allow Profile.
- Segmented starts on Bot. Filling Space starts on About. Dynamic starts on Tab 0.

## End

The selected indicator moves to Documents.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The revised plans await review. Product work stays paused.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
