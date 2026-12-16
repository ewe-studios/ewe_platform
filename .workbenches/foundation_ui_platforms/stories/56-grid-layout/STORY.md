# GridLayout

## Context

I use the component explorer to learn how GridLayout works.

## Product goals

- Arrange dashboard cards within a grid.
- Make this result observable. The original card bounds return.

## Owner's outcome

As an application user, I want to arrange dashboard cards within a grid.

## Start

The editable Dashboard contains a card that has moved.

## Behaviours

- The two cards finish in separate cells.
- The cards appear in one column within the available width.

## Examples

### Narratives

1. The editable Dashboard contains a card that has moved.
2. Choose Reset layout.
3. The original card bounds return.

### Activities

- Check the main interaction from the explorer.
- Turning Editable off prevents the same drag from moving the card.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- GridLayout groups the state used in the example. Two cards occupy adjoining cells and collision prevention is on.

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
