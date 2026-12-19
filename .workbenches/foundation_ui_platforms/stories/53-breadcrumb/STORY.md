# Breadcrumb

## Context

I want to compare a plain path with one that reports the link I choose.

## Product goals

- Read each path from Home to its current location.
- Choose a link without changing the location or leaving the page.

## Owner's outcome

I can tell which levels accept an action and which level marks my location.

<!-- story-kit-preview-start -->
[![Default and Interactive in Kit](../../design/explorer-review/reference/light/08-breadcrumb.jpg)](../../design/explorer-review/reference/light/08-breadcrumb.jpg)

Default and Interactive in Kit. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Default shows Home, Documents and Projects. Interactive adds Current after Projects.
Neither path shows a selection report. Neither path has a Reset button.

## Behaviours

- Default has three plain labels. Interactive has plain Home and three links.
- Each trail emphasizes its last label. A selection never moves this emphasis.
- A chevron separates each pair. It points toward the next label in the reading direction.
- Only Documents, Projects and Current in Interactive replace the selection report.

## Examples

### Narratives

I choose Documents in Interactive. The report reads “Selected: Documents”.
I choose Projects in Default. The report still reads “Selected: Documents”.
I choose Current in Interactive. The report now reads “Selected: Current”.

### Activities

1. Compare both paths with the [Kit image](../../design/explorer-review/reference/light/08-breadcrumb.jpg).
2. Check each link and each plain label against the [examples](features/03-story.md#scenarios).
3. Change the reading direction. Check the label order and the chevrons.

## Entities and aggregates

Each path has ordered labels and a current location. Interactive also has one optional selection report.

## End

Both paths retain their order. The last link I choose determines the single report below Interactive.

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
