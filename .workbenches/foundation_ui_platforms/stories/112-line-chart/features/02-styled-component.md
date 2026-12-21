# Feature: LineChart — Styled component

## Context

This example tracks the month and measured value. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Four line charts below Orders, with December on Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

Four line charts below Orders, with December on Conversion Rate. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Follow a monthly trend

  Rule: Interpolation changes the connection between observations

    Scenario: B3 — I compare a straight line with a stepped line
      Given the series changes between months
      When I compare a straight line with a stepped line
      Then the stepped line holds each value until the next month
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare a straight line with a stepped line | the stepped line holds each value until the next month |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Interpolation changes the connection between observations.

## Invariants

I1. Each month retains its own measurement.
I2. Repeating an observation leaves the month and measured value unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
