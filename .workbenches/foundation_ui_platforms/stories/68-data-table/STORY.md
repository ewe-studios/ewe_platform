# DataTable

## Context

I use the component explorer to learn how DataTable works.

## Product goals

- Sort and navigate records while keeping their identities.
- Make this result observable. The target cell enters the viewport.

## Owner's outcome

As an application user, I want to sort and navigate records while keeping their identities.

## Start

The full data set includes the target cell.

## Behaviours

- ID 9 appears before ID 4.
- The pinned columns stay visible and each stripe still follows its row.

## Examples

### Narratives

1. The full data set includes the target cell.
2. Choose “Cell 5:3” from Go To.
3. The target cell enters the viewport.

### Activities

- Check the main interaction from the explorer.
- Export the current data and compare the header and row values in the comma-separated values file.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- DataTable groups the state used in the example. The ID column has rows with IDs 4 and 9.

## End

The target cell enters the viewport.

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
