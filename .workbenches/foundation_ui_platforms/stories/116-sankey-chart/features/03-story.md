# Feature: SankeyChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 37 and 38 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
The final pair shows fiscal year 2025 on the left and 2024 on the right. Only the first graph includes signed growth.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Final candles above both annual income statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg)

### Read the same node in both years

At the bottom of the 953 × 1038 light Kit window, the left and right cards start at x 271 and 612.
The blue Automotive nodes sit near (351, 778) and (692, 770). B means billions of dollars.

[See the scenarios for A flow statement preserves node identity when the period changes](#scenario-reference-1).

The narrow view abbreviates some node captions. Keep the full name in the tooltip.
Apply the [annual numeric fit examples](../../102-chart/features/03-story.md#read-the-complete-annual-figures-when-the-panel-narrows).
Keep each amount and percentage complete. Only numeric lines that overflow may use 8 through 10 points.
The two card summaries stay in place when moving between years.


### Distinguish the footer from Total Revenue

Use the [last two cards](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Kit `chart_story.rs` takes the footer from the first node, Automotive.
The printed M means millions of dollars. The diagram uses billions.
Both captions read “How revenue flows into profit and expenses”.
Place a source without an incoming band one column before its earliest destination. Allow 40 pixels between nodes.
Use ten-pixel node widths. Keep even the smallest node and band at least one pixel thick.
Place the first column labels on the left and the last column labels on the right. Center intermediate labels above their nodes.
Scale the bands by the square root of their values so that small flows stay visible.

[See the scenarios for The revenue footer matches the displayed statement period](#scenario-reference-2).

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

<a id="scenario-reference-1"></a>

### Kit reference – A flow statement preserves node identity when the period changes

```gherkin
Rule: A flow statement preserves node identity when the period changes
Scenario: Inspect the first Automotive node
  Given both income statements are visible
  When I point to Automotive in fiscal year 2025
  Then one row contains a blue swatch, Automotive and $82.06B
  And the red percentage beside the node stays outside the tooltip

Scenario: Switch periods
  Given the single-row Automotive tooltip is visible
  When I point to Automotive in fiscal year 2024
  Then the previous tooltip disappears
  And the new box has Automotive as its bold first line
  And the second line contains a blue swatch and $87.60B
  And the box contains no percentage
```

<a id="scenario-reference-2"></a>

### Kit reference – The revenue footer matches the displayed statement period

```gherkin
Rule: The revenue footer matches the displayed statement period
Scenario Outline: Read the footer beneath the correct statement
  Given I can see TSLA Income Statement for <period>
  When I follow the Automotive band into Total Revenue
  Then Automotive shows <automotive>
  And Total Revenue shows <total>
  And the bold footer reads <summary>
  And the footer has no trend icon

  Examples:
    | period  | automotive | total   | summary                                           |
    | FY 2025 | $82.06B    | $94.83B | $82056.0M of revenue, down 6.3% year over year |
    | FY 2024 | $87.60B    | $97.69B | $87604.0M of revenue, down 3.5% year over year |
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
