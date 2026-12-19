# List

## Context

I use the component explorer to learn how List works.

## Product goals

- Find and return to a record in a long list.
- Make this result observable. Harbor Labs appears at the center and Veum Group stays selected.

## Owner's outcome

As an application user, I want to find and return to a record in a long list.

<!-- story-kit-preview-start -->
[![Light theme. GoTo and Options, Search, industry section headers, company rows and totals](../../design/explorer-review/reference/light/41-list.jpg)](../../design/explorer-review/reference/light/41-list.jpg)

Light theme. GoTo and Options, Search, industry section headers, company rows and totals. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open List with an empty search. I see Go To and Options above the list.
The [Kit capture](../../design/explorer-review/reference/light/41-list.jpg) shows one company in section 5.
I use a separate example with Harbor Labs for the jump.

## Behaviours

- The selected record has the matching identity.
- The row shows selection and the title stays above the row.

## Examples

### Narratives

1. Program Development has Harbor Labs as its second company in section 5. Veum Group is selected.
2. Choose “Section 5, Row 1” from Go To.
3. Harbor Labs appears at the center and Veum Group stays selected.

### Activities

- Search for Veum. Choose the company at 40.19 in Writing and Editing. Leave the company at 66.80 unselected.
- Clear the search. Check the [industry order, prices, changes and totals](checks/04-acceptance/visuals.md).
- Choose the named jump without Harbor Labs. Keep the same rows and selection.
- Disable Selectable before clicking a row and check that selection stays unchanged.

## Entities and aggregates

- The [fixed company records](checks/04-acceptance/check.md) define four visible industries. Add Harbor Labs only for the successful jump.
- Keep the query empty for the jump. Identify Veum Group by its industry and price of 66.80.

## End

Harbor Labs appears at the center and Veum Group stays selected.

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
