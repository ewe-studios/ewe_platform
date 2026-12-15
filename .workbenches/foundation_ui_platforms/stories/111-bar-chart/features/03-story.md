# Feature: BarChart — Story

## Context

This example tracks the month and signed cash flow. This example shares `ChartStory`. Kit has no separate BarChart registration. Compare signed, stacked, rounded and mixed bars. Check all four alignments and the diagonal and per-bar gradients.

## Scenarios

```gherkin
Feature: Read a cash surplus or deficit

  Rule: The legend identifies each cash flow sign

    Scenario: B4 — I open Net Cash Flow
      Given the cash flow contains both signs
      When I open Net Cash Flow
      Then the legend distinguishes Surplus from Deficit

    Scenario: B5 — I compare Orders and Refunds in the alignment examples
      Given the bar examples are open
      When I compare Orders and Refunds in the alignment examples
      Then Orders grow upwards and Refunds hang from the top
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Net Cash Flow | the legend distinguishes Surplus from Deficit |
| B5 | I compare Orders and Refunds in the alignment examples | Orders grow upwards and Refunds hang from the top |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The legend identifies each cash flow sign.

## Invariants

I1. The net amount includes the sign of each flow.
I2. Repeating an observation leaves the month and signed cash flow unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
