# Feature: BarChart — Styled component

## Context

This example tracks the month and signed cash flow. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

Radar examples above Monthly Revenue and Revenue by Region. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read a cash surplus or deficit

  Rule: The zero line separates positive and negative values

    Scenario: B3 — I compare the bars around zero
      Given the chart contains a surplus and a deficit
      When I compare the bars around zero
      Then the deficit extends below zero and the surplus extends above zero
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the bars around zero | the deficit extends below zero and the surplus extends above zero |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The zero line separates positive and negative values.

## Invariants

I1. The net amount includes the sign of each flow.
I2. Repeating an observation leaves the month and signed cash flow unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
