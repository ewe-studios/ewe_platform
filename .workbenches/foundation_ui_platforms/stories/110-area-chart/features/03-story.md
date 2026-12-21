# Feature: AreaChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 1 and 29–32 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Visitors opens the page. The later area group starts with Active Users and Sessions. Revenue vs Last Year and Intraday Price follow.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)

![End of the line group above the four area charts](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

![Subscription steps and deployment dots above Active Users and Sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

![Revenue comparison and intraday area above the first two candle cards](../../../design/explorer-review/reference/light/13-chart-page15.jpg)

![All four candle examples below the area group](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

### Compare the two bottom area plots

In the live light window at 953 × 1038 pixels, the two cards start at y 577.
The left plot spans x 288–579. Moving near (578, 730) marks the upper December endpoint near (579, 669).
The white box opens to its left at x 420–570. It reads Dec, 2025 $62K, 2024 $41K and Change +50.0%.
The change is green. Keep both year rows even when the pointer lies closer to one area.

[See the scenarios for The area chart distinguishes completed and unfinished trading sessions](#scenario-reference-1).

The time axis reads 09:30, 11:40 and 13:50. The last painted column is near x 861 with the plot ending near x 920.

<!-- shared-kit-end -->

## Context

This example tracks the date and visitor totals. This example shares `ChartStory`. Kit has no separate AreaChart registration. Compare Visitors, Active Users, Sessions, Revenue vs Last Year and Intraday Price. Check both years in the gradient example.

## Scenarios

```gherkin
Feature: Compare visitor totals over time

  Rule: Time labels delimit the reported interval

    Scenario: B4 — I open Visitors
      Given the stacked visitor example is available
      When I open Visitors
      Then Desktop and Mobile share the April to June 2025 timeline

    Scenario: B5 — I inspect Intraday Price
      Given the time series gallery is open
      When I inspect Intraday Price
      Then the chart leaves room for the rest of the day
```

<a id="scenario-reference-1"></a>

### Kit reference – The area chart distinguishes completed and unfinished trading sessions

```gherkin
Rule: The area chart distinguishes completed and unfinished trading sessions
Scenario: Cross into the unfinished trading session
  Given the December comparison is visible
  When I point to 10:16 in Intraday Price
  Then the comparison box disappears
  And a blue dot marks the price curve near (663, 804)
  And the new box reads 10:16 above Price and 147.65
  And the area ends before the right edge with room for later prices
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Visitors | Desktop and Mobile share the April to June 2025 timeline |
| B5 | I inspect Intraday Price | the chart leaves room for the rest of the day |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Time labels delimit the reported interval.

## Invariants

I1. Each daily total includes only that day’s contributions.
I2. Repeating an observation leaves the date and visitor totals unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
