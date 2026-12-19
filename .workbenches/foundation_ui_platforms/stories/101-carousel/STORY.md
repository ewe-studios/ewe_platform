# Carousel — Move through a collection

## Context

Kit registers `CarouselStory` for this panel.
The example tracks the ordered items and current position.

## Product goals

I can move through a collection in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can move through a collection. A bounded Previous or Next action moves at most one position.

<!-- story-kit-preview-start -->
[![Light theme. Basic, Custom controls, Multiple items heading and description](../../design/explorer-review/reference/light/12-carousel.jpg)](../../design/explorer-review/reference/light/12-carousel.jpg)

Light theme. Basic, Custom controls, Multiple items heading and description. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The first of three items is active.

## Behaviours

- B1. I choose Next. The second item becomes active.
- B2. I try Next at the last item without looping. The last item stays active.
- B3. I reach the last item in a bounded row. The Next control looks disabled and cannot advance.
- B4. I press Right on the first item. The centered numeral 2 appears with the second indicator selected.
- B5. I choose Previous on the second item. The first item returns.

## Examples

### Example 1 — Move through a collection

#### Narratives

1. I choose Next.
2. I check that the second item becomes active.

#### Activities

- I press Right on the first item.
- I confirm that the centered numeral 2 appears with the second indicator selected.

### Example 2 — I try Next at the last item without looping

The bounded collection shows item three of three.

#### Narratives

1. I try Next at the last item without looping.
2. I check that the last item stays active.

#### Activities

- I try Next at the last item without looping.
- Check that the last item stays active.

## Entities and aggregates

The Carousel example groups the ordered items and current position. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A bounded Previous or Next action moves at most one position. Opposite moves restore the original item away from the bounds.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Six independent examples

I see Basic, Custom controls, Multiple items, Vertical, Looping and Controlled in that order.
Basic and Custom controls each start on 1 of 3. Multiple items shows 1 through 3 of 5.
Vertical shows 1 above 2 of 3. Looping starts on 1 of 4. Controlled starts on 2 of 3.
I can move one group without changing the others. I can jump directly to a page or endpoint.
Use the [section measurements](checks/04-acceptance/visuals.md) and [55 gallery examples](features/03-story.md#scenarios).

### Keep positions when the size changes

I move each group away from its starting position. I choose XSmall, Small, Large and Medium.
Each arrow and page button follows the [size table](checks/04-acceptance/visuals.md#button-sizes-from-source).
The current pages, disabled directions and Controlled report stay unchanged.
