# Feature: PieChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 2–5 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Traffic Sources and Browser Share share the first row. Plan Mix and Revenue by Region share the second.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)

![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)
<!-- shared-kit-end -->

## Context

This example tracks the category and share. This example shares `ChartStory`. Kit has no separate PieChart registration. Compare Traffic Sources, Browser Share, Plan Mix and Revenue by Region. Check the gaps between the Plan Mix slices.

## Scenarios

```gherkin
Feature: Compare shares of a total

  Rule: Each pie card retains its category labels or legend

    Scenario: B4 — I compare Traffic Sources and Browser Share
      Given the pie examples are available
      When I compare Traffic Sources and Browser Share
      Then the first uses a disk and the second uses a ring

    Scenario: B5 — I open Revenue by Region in the pie group
      Given the pie group is open
      When I open Revenue by Region in the pie group
      Then each labeled slice identifies its region
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare Traffic Sources and Browser Share | the first uses a disk and the second uses a ring |
| B5 | I open Revenue by Region in the pie group | each labeled slice identifies its region |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Each pie card retains its category labels or legend.

## Invariants

I1. A share uses the total across all sources.
I2. Repeating an observation leaves the category and share unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
