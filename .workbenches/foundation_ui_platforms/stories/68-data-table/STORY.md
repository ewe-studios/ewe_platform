# DataTable

## Context

I use DataTable to compare stock quotes in the component explorer.
The identifier (ID) keeps a stock record distinct when two records have the same symbol.

## Product goals

- Sort and navigate records while keeping their identities.
- Keep the first four columns and Price visible while I compare the middle columns.

## Owner's outcome

As an application user, I want to sort and navigate records while keeping their identities.

<!-- story-kit-preview-start -->
[![Light theme. Stock table, column headers, rows and totals footer](../../design/explorer-review/reference/light/20-datatable.jpg)](../../design/explorer-review/reference/light/20-datatable.jpg)

Light theme. Stock table, column headers, rows and totals footer. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The initial table has 5000 rows, 45 columns and two group rows.

## Behaviours

- Descending Symbol places XYZ before DEF and ABC. Each record keeps its price.
- The pinned columns stay visible and each stripe still follows its row.

## Examples

### Narratives

1. The initial table has 5000 rows, 45 columns and two group rows.
2. Choose “Cell 5:3” from Go To.
3. The sixth row and Symbol meet at the selected cell. The footer adds “· cell 5:3”.

### Activities

- Change the row count, density, header height and extra columns.
- Sort, resize, move and select. Check the same records after horizontal and vertical scrolling.
- Jump to Cell 10:7. Clear the selection and verify that both totals stay unchanged.
- Export the current data and compare the header and row values in the comma-separated values file.

## Entities and aggregates

- The gallery has one stock table. The joined toolbar controls that table.
- The footer separates totals from visible ranges and the selected cell.
- The base example sorts identifiers 4 and 9 directly. The gallery has no sort icon on ID.

## End

The sixth row and Symbol meet at the selected cell. The footer adds “· cell 5:3”.

## Checks

[Measured Kit layout and remaining checks](checks/04-acceptance/visuals.md)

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
