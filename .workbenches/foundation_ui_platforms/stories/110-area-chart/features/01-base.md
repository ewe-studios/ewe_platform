# Feature: AreaChart — Base

## Context

This example tracks the date and visitor totals. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare visitor totals over time

  Rule: Each daily total includes only that day’s contributions

    Scenario: B1 — I combine those visitor counts
      Given one day has 20 desktop and 10 mobile visitors
      When I combine those visitor counts
      Then the day totals 30 visitors

    Scenario: B2 — I remove the mobile contribution
      Given the day has 20 desktop and 10 mobile visitors
      When I remove the mobile contribution
      Then the day totals 20 without the old contribution
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I combine those visitor counts | the day totals 30 visitors |
| B2 | I remove the mobile contribution | the day totals 20 without the old contribution |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Each daily total includes only that day’s contributions.

## Invariants

I1. Each daily total includes only that day’s contributions.
I2. Repeating an observation leaves the date and visitor totals unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
