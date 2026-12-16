# Feature: BarChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 10–24 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Read the fifteen bars in eight rows at two columns. The second Orders example spans the final row.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

![Monthly Revenue and regional bars above Visitors by Device and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

![Device stacks and Signups above solid Orders and Refunds](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

![Solid Orders and Refunds above Top Products and Page Views](../../../design/explorer-review/reference/light/13-chart-page6.jpg)

![Horizontal product and page bars above Net Cash Flow and Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg)

![Net Cash Flow and Downloads above shaded Refunds and Page Views](../../../design/explorer-review/reference/light/13-chart-page8.jpg)

![Shaded Refunds and Page Views above Top Products and Sessions](../../../design/explorer-review/reference/light/13-chart-page9.jpg)

![Shaded Top Products and Sessions above full-width Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg)

![Full-width Orders above Monthly Recurring Revenue and Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page11.jpg)
<!-- shared-kit-end -->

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
