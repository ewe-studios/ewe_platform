# Feature: Plot — Story

## Context

This example tracks the scale and selected point. This example shares `ChartStory`. Kit has no separate Plot registration. Plot supplies the scale and guide for the shared example. Map 1 and 3 to 100 and 0 respectively. Compare the moving guide with the monthly revenue reading.

## Scenarios

```gherkin
Feature: Locate a value on a plot

  Rule: Clearing selection removes the temporary reading

    Scenario: B4 — I inspect two months on the revenue line
      Given the monthly revenue line has two distinct values
      When I inspect two months on the revenue line
      Then the displayed amount follows the selected month

    Scenario: B5 — I clear the selection
      Given a point is selected
      When I clear the selection
      Then the temporary value closes
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect two months on the revenue line | the displayed amount follows the selected month |
| B5 | I clear the selection | the temporary value closes |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Clearing selection removes the temporary reading.

## Invariants

I1. A linear position requires distinct domain endpoints.
I2. Repeating an observation leaves the scale and selected point unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
