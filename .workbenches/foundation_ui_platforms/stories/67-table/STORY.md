# Table

## Context

I use the component explorer to learn how Table works.

## Product goals

- Read invoice amounts beneath the correct headings.
- Make this result observable. Both show Credit Card and $250.00 in their Method and Amount columns.

## Owner's outcome

As an application user, I want to read invoice amounts beneath the correct headings.

## Start

The Default and Bordered sections show the same invoices.

## Behaviours

- INV001 keeps Paid and Credit Card in the two cells under Status.
- The amount remains aligned with other amounts and the border encloses the cells.

## Examples

### Narratives

1. The Default and Bordered sections show the same invoices.
2. Compare INV001 in both sections.
3. Both show Credit Card and $250.00 in their Method and Amount columns.

### Activities

- Check the main interaction from the explorer.
- Changing size preserves the invoice order.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Table groups the state used in the example. The Status header spans status and payment method.

## End

Both show Credit Card and $250.00 in their Method and Amount columns.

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
