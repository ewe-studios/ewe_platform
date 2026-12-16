# VirtualList

## Context

I use the component explorer to learn how VirtualList works.

## Product goals

- Reach a distant row without rendering the entire list.
- Make this result observable. Row 25 appears centered vertically.

## Owner's outcome

As an application user, I want to reach a distant row without rendering the entire list.

## Start

The Standard data set and Both axes are selected.

## Behaviours

- The visible range includes row 50 and excludes row 1.
- Row 25 appears in the middle of the viewport.

- Check the [five grid states](checks/04-acceptance/visuals.md) and [17 gallery examples](checks/04-acceptance/gallery.feature).

## Examples

### Narratives

1. The Standard data set and Both axes are selected.
2. Choose Bottom, Row 50 and Center 25.
3. Row 25 appears centered vertically.

### Activities

- Check the main interaction from the explorer.
- For Short, verify that a fitting axis has no scroll distance.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- VirtualList groups the state used in the example. The virtual list contains 5000 rows of height 30 pixels with four pixels between rows.

## End

Row 25 appears centered vertically.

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
