# Feature: LineChart — Story

## Context

This example tracks the month and measured value. This example shares `ChartStory`. Kit has no separate LineChart registration. Compare monthly revenue, straight conversion segments, stepped subscriptions and deployment dots.

## Scenarios

```gherkin
Feature: Follow a monthly trend

  Rule: Each trend card shows its specified connection or point style

    Scenario: B4 — I open Deploys
      Given the line examples show monthly data
      When I open Deploys
      Then a dot identifies each monthly observation

    Scenario: B5 — I open Active Subscriptions
      Given the line group is open
      When I open Active Subscriptions
      Then the line changes in steps
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Deploys | a dot identifies each monthly observation |
| B5 | I open Active Subscriptions | the line changes in steps |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Each trend card shows its specified connection or point style.

## Invariants

I1. Each month retains its own measurement.
I2. Repeating an observation leaves the month and measured value unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
