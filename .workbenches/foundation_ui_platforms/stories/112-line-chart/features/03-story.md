# Feature: LineChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use only the named chart examples in this story. Other charts can share the same image.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![line chart in the Kit gallery, 13-chart-page3 with light theme](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

![line chart in the Kit gallery, 13-chart-page4 with light theme](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

![line chart in the Kit gallery, 13-chart-page11 with light theme](../../../design/explorer-review/reference/light/13-chart-page11.jpg)

![line chart in the Kit gallery, 13-chart-page12 with light theme](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

![line chart in the Kit gallery, 13-chart-page13 with light theme](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

![line chart in the Kit gallery, 13-chart-page14 with light theme](../../../design/explorer-review/reference/light/13-chart-page14.jpg)
<!-- shared-kit-end -->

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
