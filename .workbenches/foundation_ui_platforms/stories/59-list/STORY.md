# List

## Context

I use the component explorer to learn how List works.

## Product goals

- Find and return to a record in a long list.
- Make this result observable. Section 5 Row 1 appears within the list viewport.

## Owner's outcome

As an application user, I want to find and return to a record in a long list.

## Start

The List example contains five or more sections.

## Behaviours

- The selected record has the matching identity.
- The row shows selection and the title stays above the row.

## Examples

### Narratives

1. The List example contains five or more sections.
2. Choose “Section 5, Row 1” from Go To.
3. Section 5 Row 1 appears within the list viewport.

### Activities

- Check the main interaction from the explorer.
- Disable Selectable before clicking a row and check that selection stays unchanged.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- List groups the state used in the example. The active search shows one matching record and selection is enabled.

## End

Section 5 Row 1 appears within the list viewport.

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
