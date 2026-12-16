# Separator

## Context

I use the component explorer to learn how Separator works.

## Product goals

- See the boundary between adjacent regions.
- Make this result observable. Horizontal lines span across content and vertical lines divide adjacent items.

## Owner's outcome

As an application user, I want to see the boundary between adjacent regions.

## Start

The Horizontal and Vertical examples are visible.

## Behaviours

- Focus moves from Before to After without a stop at the separator.
- The labels remain readable and the line patterns differ.

## Examples

### Narratives

1. The Horizontal and Vertical examples are visible.
2. Inspect the solid and dashed examples.
3. Horizontal lines span across content and vertical lines divide adjacent items.

### Activities

- Check the main interaction from the explorer.
- The label remains between the two horizontal line segments.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Separator groups the state used in the example. A region contains Before, a separator, and After.

## End

Horizontal lines span across content and vertical lines divide adjacent items.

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
