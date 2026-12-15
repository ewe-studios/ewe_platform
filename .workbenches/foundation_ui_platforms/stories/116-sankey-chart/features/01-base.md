# Feature: SankeyChart — Base

## Context

This example tracks the source, destination and amount. Observe the result without a window or theme.

## Scenarios

```gherkin
Feature: Trace a flow between accounts

  Rule: Every flow connects a specific source and destination

    Scenario: B1 — I trace the profit branch
      Given revenue sends 60 to costs and 40 to profit
      When I trace the profit branch
      Then the branch carries 40 from revenue to profit

    Scenario: B2 — I inspect the costs branch
      Given the branches carry 60 to costs and 40 to profit
      When I inspect the costs branch
      Then its amount stays 60 and excludes profit
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I trace the profit branch | the branch carries 40 from revenue to profit |
| B2 | I inspect the costs branch | its amount stays 60 and excludes profit |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Every flow connects a specific source and destination.

## Invariants

I1. Every flow connects a specific source and destination.
I2. Repeating an observation leaves the source, destination and amount unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
