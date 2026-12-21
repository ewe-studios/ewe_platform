# Feature: Plot — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 10 and 12 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Monthly Revenue shows the money scale. Visitors by Device shows the four-part stack and a guide for each day.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Monthly Revenue and regional bars above Visitors by Device and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

![Device stacks and Signups above solid Orders and Refunds](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

### Read the first device guide

In the live light Kit window at 953 × 1038 pixels, align the device baseline at y 464.
The eight centers run from x 306 to 562. The Apr 1 guide covers x 295–316.
Point near (305, 423). The white box occupies approximately x 312–463 and y 264–415.
Use Apr 1 as the heading. Under it place desktop 222, mobile 111, tablet 67 and watch 28.
Each row has a blue marker from darkest to lightest. The final total 428 has no marker.
Keep numbers right aligned. Moving down to the date at y 477 clears both box and guide.

<!-- shared-kit-end -->

## Context

This example tracks the scale and selected point. This example shares `ChartStory`. Kit has no separate Plot registration. Plot supplies the scale and guide for the shared example. Map 1 and 3 to 100 and 0 respectively. Compare the moving guide with the monthly revenue reading.

## Scenarios

```gherkin
Feature: Locate a value on a plot

  Rule: Clearing selection removes the temporary reading

    Scenario: B4 — I inspect two months on the revenue line
      Given the monthly revenue line has two distinct values
      When I inspect two months on the revenue line
      Then the displayed amount follows the selected month

    Scenario: B5 — I clear the selection
      Given a point is selected
      When I clear the selection
      Then the temporary value closes
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect two months on the revenue line | the displayed amount follows the selected month |
| B5 | I clear the selection | the temporary value closes |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Clearing selection removes the temporary reading.

## Invariants

I1. A linear position requires distinct domain endpoints.
I2. Repeating an observation leaves the scale and selected point unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
