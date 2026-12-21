# Feature: BarChart — Base

## Context

This example tracks the month and signed cash flow. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read a cash surplus or deficit

  Rule: The net amount includes the sign of each flow

    Scenario: B1 — I read their net flow
      Given two months have flows of 30 and minus 10
      When I read their net flow
      Then the net flow is 20

    Scenario: B2 — I inspect the deficit month
      Given one month has a deficit of 10
      When I inspect the deficit month
      Then its value remains minus 10
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I read their net flow | the net flow is 20 |
| B2 | I inspect the deficit month | its value remains minus 10 |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. The net amount includes the sign of each flow.

## Invariants

I1. The net amount includes the sign of each flow.
I2. Repeating an observation leaves the month and signed cash flow unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
