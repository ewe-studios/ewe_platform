# Command

## Context

I use Command in an application to find and invoke a command.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Command to find and invoke a command.

## Owner's outcome

I can find and invoke a command on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Inline, Dialog, Quick actions, Scrollable](../../design/explorer-review/reference/light/19-command.jpg)](../../design/explorer-review/reference/light/19-command.jpg)

Light theme. Inline, Dialog, Quick actions, Scrollable. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Command control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The query calc matches disabled Calculator.
2. I attempt to confirm Calculator.
3. I observe that the application receives no command action.

#### Activities

- I attempt to confirm Calculator.
- I confirm that the application receives no command action.

### Example 2

#### Narratives

1. The inline command example shows Calendar as a result.
2. I confirm Calendar.
3. I observe that the gallery shows section 0, row 0 under Last confirmed.

#### Activities

- I confirm Calendar.
- I confirm that the gallery shows section 0, row 0 under Last confirmed.

## Entities and aggregates

- Command holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the gallery shows section 0, row 0 under Last confirmed.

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

## Search for a stock

I open Search Stocks and see five Popular quotes. I type “tesla” and confirm Tesla, Inc.
The dialog closes. Last confirmed shows TSLA.US.
I open Search Stocks again. The field is empty and the five Popular quotes return.
An unmatched query shows “No stock found.” and keeps my previous confirmation.

[First view](../../design/explorer-review/reference/light/19-command.jpg) · [Lower sections](../../design/explorer-review/reference/light/19-command-page2.jpg)
