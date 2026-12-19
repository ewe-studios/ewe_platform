# Feature: PieChart — Base

## Context

This example tracks the category and share. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare shares of a total

  Rule: A share uses the total across all sources

    Scenario: B1 — I read the first share
      Given two sources have 30 and 70 visitors
      When I read the first share
      Then the first source accounts for 30 percent

    Scenario: B2 — I inspect the second source
      Given the second source accounts for 70 of 100 visitors
      When I inspect the second source
      Then the first share does not replace the second share of 70 percent
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I read the first share | the first source accounts for 30 percent |
| B2 | I inspect the second source | the first share does not replace the second share of 70 percent |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A share uses the total across all sources.

## Invariants

I1. A share uses the total across all sources.
I2. Repeating an observation leaves the category and share unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
