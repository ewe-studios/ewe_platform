# Tree

## Context

I use the component explorer to learn how Tree works.

## Product goals

- Explore folders and reach a specific file.
- Make this result observable. Selection details show the same item as the selected tree row.

## Owner's outcome

As an application user, I want to explore folders and reach a specific file.

<!-- story-kit-preview-start -->
[![Light theme. Select Item and File tree](../../design/explorer-review/reference/light/83-tree.jpg)](../../design/explorer-review/reference/light/83-tree.jpg)

Light theme. Select Item and File tree. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Select Item appears above File tree. The browser sample opens gpui-component, crates and ui.

## Behaviours

- The child becomes selected and the parent stays expanded.
- The file has the selection mark and remains indented below its parent.

## Examples

### Narratives

1. Select Item appears above File tree. The browser sample opens gpui-component, crates and ui.
2. Click src and select tree.rs. Read index 4 and the path gpui-component/crates/component/src/tree.rs.
3. Selection details show the same item as the selected tree row.

### Activities

- Select Item chooses a loaded root. The browser root is gpui-component at index 0.
- Inspect the file menu. Enter requests Rename. Commands log their targets and leave files and the clipboard unchanged.
- Collapsing a folder hides its descendants from the visible rows.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Tree groups the state used in the example. Each row has a label, a path and a depth.

## End

Selection details show the same item as the selected tree row.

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
