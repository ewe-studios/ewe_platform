# Feature: LineChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 25–28 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Read Monthly Recurring Revenue and Conversion Rate above Active Subscriptions and Deploys. The wide Orders bars above them belong to the preceding group.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Four line plots on page 12

In the 1141 × 1399 image, the left column spans x 271–689. The right column spans x 706–1124.
The upper cards start at y 522. The lower pair starts at y 938.
Keep the four plots clear below their strokes. The area examples start after this group.

| Position | Card | Distinct marks |
| --- | --- | --- |
| Upper left | Monthly Recurring Revenue | Smooth line. The money scale runs from $0 to $56K in $14K steps. Show Jan, May, Aug and Dec. |
| Upper right | Conversion Rate | Straight segments connect twelve points. The December hover shows a blue dot with a halo and a box below it. |
| Lower left | Active Subscriptions | Eleven vertical rises separate the level runs. Each change occurs at the next month. |
| Lower right | Deploys | Twelve dark dots follow a smooth curve. May has the highest dot. |

Use [monthly values](../../102-chart/checks/04-acceptance/values.md#monthly-metrics).
Monthly recurring revenue (MRR) uses the Mrr column. K means one thousand.

[See the scenarios for The conversion trend exposes its final data point](#scenario-reference-1).

![Four line charts below Orders, with December on Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

![Full-width Orders above Monthly Recurring Revenue and Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page11.jpg)

![Subscription steps and deployment dots above Active Users and Sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

![End of the line group above the four area charts](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

### Read the end of the revenue curve

The light 953 × 1038 Mac window shows Monthly Recurring Revenue to the left of Conversion Rate.
The curve uses horizontal rules at $0, $14K, $28K, $42K and $56K.
The time labels read Jan, May, Aug and Dec. The series name MRR means monthly recurring revenue.

[See the scenarios for The final line marker remains readable](#scenario-reference-2).

<!-- shared-kit-end -->

## Context

This example tracks the month and measured value. This example shares `ChartStory`. Kit has no separate LineChart registration. Compare Monthly Recurring Revenue, straight conversion segments, stepped subscriptions and deployment dots.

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

<a id="scenario-reference-1"></a>

### Kit reference – The conversion trend exposes its final data point

```gherkin
Rule: The conversion trend exposes its final data point
Scenario: Read the last conversion point
  Given I see the four line plots
  When I point at December on Conversion Rate
  Then the box shows Dec above Conversion % and 3.31
  And the highlighted point stays on the last straight segment
  And all twelve deployment dots remain visible on the lower right
```

<a id="scenario-reference-2"></a>

### Kit reference – The final line marker remains readable

```gherkin
Rule: The final line marker remains readable
Scenario: Read the last marker
  Given Monthly Recurring Revenue starts its card at y 577
  When I point near (569, 674) on the final segment
  Then the endpoint has a blue dot inside a larger pale circle near (579, 669)
  And a white box to the left shows Dec above a blue swatch, MRR and $53K
  And the footnote still compares $53K in December with $39K in January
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
