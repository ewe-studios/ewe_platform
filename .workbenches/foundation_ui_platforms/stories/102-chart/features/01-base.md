# Feature: Chart — Base

## Context

This example tracks the series and summary. Observe the result without a window or theme.

## Scenarios

```gherkin
Feature: Read values across chart families

  Rule: Each summary follows its own series

    Scenario: B1 — I change one product score
      Given a report contains cash flow and product scores
      When I change one product score
      Then the summary reports the new score

    Scenario: B2 — I read the report without a pointer
      Given a report contains signed cash flows
      When I read the report without a pointer
      Then the signed cash flow remains available in the summary
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I change one product score | the summary reports the new score |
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
