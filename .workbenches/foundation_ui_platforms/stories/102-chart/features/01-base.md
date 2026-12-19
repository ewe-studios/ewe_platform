# Feature: Chart — Base

## Context

This example tracks the series and summary. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/light/13-chart.jpg)](../../../design/explorer-review/reference/light/13-chart.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read values across chart families

  Rule: Each summary follows its own series

    Scenario: B1 — the application changes one product score
      Given a report contains cash flow and product scores
      When the application changes one product score
      Then the summary reports the new score

    Scenario: B2 — I read the report without a pointer
      Given a report contains signed cash flows
      When I read the report without a pointer
      Then the signed cash flow remains available in the summary
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | the application changes one product score | the summary reports the new score |
| B2 | I read the report without a pointer | the signed cash flow remains available in the summary |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Each summary follows its own series.

## Invariants

I1. Each summary follows its own series.
I2. Repeating an observation leaves the series and summary unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Independent input examples

Change only Alpha Performance from 88 to 94. Expect Beta Performance to remain 72.
Subtract expenses from revenue. Expect January 9,000, June −900 and August −600.
Keep these signs in the accessible summary. The gallery has no edit action.
