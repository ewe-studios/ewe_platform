# Feature: RadarChart — Base

## Context

This example tracks the dimension and product score. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare two product profiles

  Rule: Scores belong to one product and dimension

    Scenario: B1 — I select Beta on that dimension
      Given Alpha and Beta score 3 and 5 on one dimension
      When I select Beta on that dimension
      Then the score reads 5

    Scenario: B2 — I change Alpha to 4
      Given Alpha scores 3 and Beta scores 5
      When I change Alpha to 4
      Then Beta still scores 5
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select Beta on that dimension | the score reads 5 |
| B2 | I change Alpha to 4 | Beta still scores 5 |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Scores belong to one product and dimension.

## Invariants

I1. Scores belong to one product and dimension.
I2. Repeating an observation leaves the dimension and product score unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
