# Feature: AreaChart — Story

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
