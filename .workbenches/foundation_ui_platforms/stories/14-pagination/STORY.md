# Pagination

## Context

I use Pagination in an application to move through numbered result pages.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Pagination to move through numbered result pages.

## Owner's outcome

I can move through numbered result pages on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Visible Pages, Compact Style, Disabled](../../design/explorer-review/reference/light/51-pagination.jpg)](../../design/explorer-review/reference/light/51-pagination.jpg)

Light theme. Default, Visible Pages, Compact Style, Disabled. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Pagination control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. There are five pages and page five is current.
2. I activate Next.
3. I observe that page five remains current and no page change fires.

#### Activities

- I activate Next.
- I confirm that page five remains current and no page change fires.

### Example 2

#### Narratives

1. The Visible Pages example has page two selected.
2. I activate Previous.
3. I observe that page one becomes current again and Previous shows disabled.

#### Activities

- I activate Previous.
- I confirm that page one becomes current again and Previous shows disabled.

## Entities and aggregates

- Pagination holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that page one becomes current again and Previous shows disabled.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check records and source links. |

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

I own my input choices. The control reports the result.
The host owns device input. The gallery owns its route and fixture.
See the [source evidence](research/01-source.md).

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery examples

I open [four sections in Kit order](checks/04-acceptance/visuals.md) at Medium.
I select 6 in Default and 50 in Visible Pages. I use the left compact arrow twice.
I change the size from Small to Large. I still have pages 6, 50, 1 and 4.
I cannot move past either endpoint or change the disabled example.
The [eleven examples](features/03-story.md#scenarios) give the individual inputs and results.
