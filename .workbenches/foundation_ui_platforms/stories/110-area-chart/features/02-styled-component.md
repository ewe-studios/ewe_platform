# Feature: AreaChart — Styled component

## Context

This example tracks the date and visitor totals. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

Visitors above Traffic Sources and Browser Share, with the next row below. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare visitor totals over time

  Rule: The stacked boundary represents the daily total

    Scenario: B3 — I compare the two filled bands
      Given the chart stacks desktop and mobile visits
      When I compare the two filled bands
      Then the upper boundary shows their combined total
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the two filled bands | the upper boundary shows their combined total |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The stacked boundary represents the daily total.

## Invariants

I1. Each daily total includes only that day’s contributions.
I2. Repeating an observation leaves the date and visitor totals unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
