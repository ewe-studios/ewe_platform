# Rating

## Context

I use Rating in an application to set a star rating.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Rating to set a star rating.

## Owner's outcome

I can set a star rating on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Disabled, Color](../../design/explorer-review/reference/light/56-rating.jpg)](../../design/explorer-review/reference/light/56-rating.jpg)

Light theme. Default, Disabled, Color. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Rating control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. An editable five-star rating is at two.
2. I select its fourth star.
3. I observe that the rating changes to four.

#### Activities

- I select its fourth star.
- I confirm that the rating changes to four.

### Example 2

#### Narratives

1. The read-only example displays two stars.
2. I click its fourth star.
3. I observe that the example still displays two stars.

#### Activities

- I click its fourth star.
- I confirm that the example still displays two stars.

### Example 3

#### Narratives

1. I open Rating at Medium. Default, Disabled and Color show three, two and three stars.
2. I select five in Color. Default keeps three.
3. I select four in Default. Both editable rows show four.
4. I choose Large. All stars grow and Disabled keeps two.

#### Activities

- I preview a fourth star and leave without changing my rating.
- I select a filled star to clear it and all later stars.
- I compare the [eleven examples](features/03-story.md#scenarios) against the [Kit layout](checks/04-acceptance/visuals.md).

## Entities and aggregates

- Rating holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see my choices in both editable rows. Disabled keeps two green stars.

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
