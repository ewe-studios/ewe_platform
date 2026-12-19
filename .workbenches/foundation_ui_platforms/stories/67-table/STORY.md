# Table

## Context

I use the component explorer to learn how Table works.

## Product goals

- Read invoice amounts beneath the correct headings.
- Make this result observable. Both show Credit Card and $250.00. Only Bordered labels the Method column.

## Owner's outcome

As an application user, I want to read invoice amounts beneath the correct headings.

<!-- story-kit-preview-start -->
[![Light theme. Default, Bordered](../../design/explorer-review/reference/light/74-table.jpg)](../../design/explorer-review/reference/light/74-table.jpg)

Light theme. Default, Bordered. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Default shows seven invoices and Bordered repeats the first six.

## Behaviours

- INV001 keeps Paid and Credit Card in the two cells under Status.
- The amount remains aligned with other amounts and the border encloses the cells.

## Examples

### Narratives

1. Default shows seven invoices and Bordered repeats the first six.
2. Compare INV001 in both sections.
3. Both show Credit Card and $250.00. Only Bordered labels the Method column.

### Activities

- Check the main interaction from the explorer.
- Changing size preserves the invoice order.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Table groups the state used in the example. In Default, the Status header spans status and payment method.

## End

Both show Credit Card and $250.00. Only Bordered labels the Method column.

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

## Compare the sections

Default groups status and method under Status. Only Default includes the total and caption.
Bordered replaces the status tags with a separate Method heading and shades every second row.
Move between rows and leave the tables. Each row recovers its previous fill.
Use [the section measurements](checks/04-acceptance/visuals.md) and [all fifteen cases](features/03-story.md#scenarios).
