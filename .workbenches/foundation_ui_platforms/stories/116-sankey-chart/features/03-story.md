# Feature: SankeyChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 37 and 38 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
The final pair shows fiscal year 2025 on the left and 2024 on the right. Only the first graph includes signed growth.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Final candles above both annual income statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg)
<!-- shared-kit-end -->

## Context

This example tracks the source, destination and amount. This example shares `ChartStory`. Kit has no separate SankeyChart registration. Compare the two statement periods. Check the source, destination and amount on each branch against the period data.

## Scenarios

```gherkin
Feature: Trace a flow between accounts

  Rule: Each statement reports only its own period

    Scenario: B4 — I inspect an income statement node
      Given the gallery shows an income statement
      When I inspect an income statement node
      Then its label identifies the account and amount

    Scenario: B5 — I move to the next statement period
      Given another statement period is available
      When I move to the next statement period
      Then the heading and flows refer to that period
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect an income statement node | its label identifies the account and amount |
| B5 | I move to the next statement period | the heading and flows refer to that period |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Each statement reports only its own period.

## Invariants

I1. Every flow connects a specific source and destination.
I2. Repeating an observation leaves the source, destination and amount unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
