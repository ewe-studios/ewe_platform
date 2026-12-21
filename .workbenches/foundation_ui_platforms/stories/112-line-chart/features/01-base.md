# Feature: LineChart — Base

## Context

This example tracks the month and measured value. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Four line charts below Orders, with December on Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Follow a monthly trend

  Rule: Each month retains its own measurement

    Scenario: B1 — I select February
      Given January has 3 deployments and February has 5
      When I select February
      Then the reading gives 5 deployments

    Scenario: B2 — I return to January
      Given I read 5 for February after 3 for January
      When I return to January
      Then the reading no longer shows 5 and gives 3 deployments
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select February | the reading gives 5 deployments |
| B2 | I return to January | the reading no longer shows 5 and gives 3 deployments |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Each month retains its own measurement.

## Invariants

I1. Each month retains its own measurement.
I2. Repeating an observation leaves the month and measured value unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
