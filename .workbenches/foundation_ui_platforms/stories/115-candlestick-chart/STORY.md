# CandlestickChart — Read daily price ranges

## Context

This example shares `ChartStory`. Kit has no separate CandlestickChart registration.
The example tracks the session and four prices.

## Product goals

I can read daily price ranges in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read daily price ranges. Each session retains its four quoted prices.

<!-- story-kit-preview-start -->
[![All four candle examples below the area group](../../design/explorer-review/reference/light/13-chart-page16.jpg)](../../design/explorer-review/reference/light/13-chart-page16.jpg)

All four candle examples below the area group. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

A session opens at 10, reaches 14 and 9, and closes at 12.

## Behaviours

- B1. I read the range. The low is 9 and the high is 14.
- B2. I change the body width. The opening and closing prices remain 10 and 12.
- B3. I compare narrow and wide bodies. The widths differ and the wicks reach the same extremes.
- B4. I compare Daily and Every tenth label. The second card shows fewer dates for the same 40 sessions.
- B5. I inspect the closing summary. The closing value matches the last session.

## Examples

### Example 1 — Read daily price ranges

#### Narratives

1. I read the range.
2. I check that the low is 9 and the high is 14.

#### Activities

- I compare Daily and Every tenth label.
- I confirm that the second card shows fewer dates for the same 40 sessions.

### Example 2 — I change the body width

The session opens at 10 and closes at 12.

#### Narratives

1. I change the body width.
2. I check that the opening and closing prices remain 10 and 12.

#### Activities

- I change the body width.
- Check that the opening and closing prices remain 10 and 12.

## Entities and aggregates

The CandlestickChart example groups the session and four prices. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Each session retains its four quoted prices. Date spacing leaves the session count unchanged.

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

[Chart](../102-chart/STORY.md) · [Plot](../109-plot/STORY.md)
