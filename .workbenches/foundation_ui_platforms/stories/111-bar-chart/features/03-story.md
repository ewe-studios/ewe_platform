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

### Compare the bar label with the pointer value

These live observations use the narrow light Kit window. The guide covers the selected category even above a short bar.
The box opens beside the pointer and can move left when space runs out.
K means thousands in the rounded labels. Preserve full counts in the two blue tooltips.

[See the scenarios for A bar category reports its value away from the bar tip](#scenario-reference-1).

In Net Cash Flow the June column hangs below zero. Its amount in the box is red.
The February Sessions example belongs to the rounded bars directly beside the second Top Products card.


### Compare solid and shaded bars

Compare [the horizontal pair](../../../design/explorer-review/reference/light/13-chart-page6.jpg) with [the shaded examples](../../../design/explorer-review/reference/light/13-chart-page9.jpg).
Kit `chart_story.rs` changes opacity across each bar from 100% to 70% on cards 19–23.
The two ends of a bar have the same shading. Card 24 uses one diagonal gradient across the chart.

[See the scenarios for Shaded bars keep category order when their direction changes](#scenario-reference-2).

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

<a id="scenario-reference-1"></a>

### Kit reference – A bar category reports its value away from the bar tip

```gherkin
Rule: A bar category reports its value away from the bar tip
Scenario Outline: Read a category away from the bar tip
  Given the final bar heights are visible in <card>
  When I point above the <month> bar inside the plot
  Then the box heading reads <heading>
  And its row reads <series> and <value>
  And the row marker is <color>
  And the printed bar label remains <label>

  Examples:
    | card          | month | heading  | series    | value | color | label |
    | Net Cash Flow | June  | Jun 2025 | Net       | -$900 | red   | -$900 |
    | Downloads     | Feb   | Feb      | Downloads | 1819  | blue  | 1.8K  |
    | Sessions      | Feb   | Feb      | Sessions  | 37784 | blue  | 38K   |
```

<a id="scenario-reference-2"></a>

### Kit reference – Shaded bars keep category order when their direction changes

```gherkin
Rule: Shaded bars keep category order when their direction changes
Scenario Outline: Reverse the direction without reversing the categories
  Given I have read the solid <title> bars from top to bottom
  When I scroll to the shaded <title> card
  Then the bars start at the <edge> edge
  And the first row shows <first> with <largest>
  And the last row shows <last> with <smallest>
  And the shading varies vertically within each bar

  Examples:
    | title        | edge  | first    | largest | last     | smallest |
    | Page Views   | left  | /pricing | 18K     | /about   | 2.9K     |
    | Top Products | right | Pro plan | 3.2K    | Training | 310      |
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

### Follow a category

[Compare vertical bars](../../../design/explorer-review/reference/light/13-chart-page6.jpg) and [shaded bars](../../../design/explorer-review/reference/light/13-chart-page9.jpg).

```gherkin
Rule: The band follows the selected category
Scenario: Move across monthly categories
  Given I see the monthly bars
  When I point above a bar inside the plot
  Then a band marks its category
  When I move across categories
  Then the band moves to the new selection
  And the selected bar keeps its original shading
  And other bars retain 55 percent of their original opacity
  When I leave the plot
  Then the band disappears
  And all bars return to their original appearance
```

A vertical band follows columns. A horizontal band follows rows, including rows in reverse order.
Visitors by Device keeps one band across the stack. Its four readings and total stay together.
