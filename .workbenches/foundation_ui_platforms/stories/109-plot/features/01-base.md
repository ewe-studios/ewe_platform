# Feature: Plot — Base

## Context

This example tracks the scale and selected point. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Monthly Revenue and regional bars above Visitors by Device and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Locate a value on a plot

  Rule: A linear position requires distinct domain endpoints

    Scenario: B1 — I locate value 2
      Given values from 1 to 3 map to positions from 100 to 0
      When I locate value 2
      Then its position is 50

    Scenario: B2 — I request a position when both endpoints equal 2
      Given the only domain value is 2
      When I request a position when both endpoints equal 2
      Then the scale supplies no position
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I locate value 2 | its position is 50 |
| B2 | I request a position when both endpoints equal 2 | the scale supplies no position |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A linear position requires distinct domain endpoints.

## Invariants

I1. A linear position requires distinct domain endpoints.
I2. Repeating an observation leaves the scale and selected point unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
