# Feature: PieChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 2–5 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Traffic Sources and Browser Share share the first row. Plan Mix and Revenue by Region share the second.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)

![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

### Separate the opening sweep from slice spacing

The [opening image](../../../design/explorer-review/reference/light/13-chart.jpg) catches the clockwise sweep before it ends.
The [next image](../../../design/explorer-review/reference/light/13-chart-page2.jpg) shows the lower pair after the sweep.
Kit `pie_chart.rs` starts the regional label fade at 70% of the sweep.
The card text and values come from Kit `chart_story.rs` and the [four data tables](../../102-chart/checks/04-acceptance/values.md#traffic-sources).

| Card | Caption and legend from left to right | Bold summary | Muted note |
| --- | --- | --- | --- |
| Traffic Sources | June 2025 · Direct, Organic Search, Social, Referral, Email | Organic Search brings 42% of traffic | 16K visitors across five channels |
| Browser Share | June 2025 · Chrome, Safari, Edge, Firefox, Other | Chrome leads by 44 points | Share of sessions by browser family |
| Plan Mix | June 2025 · Free, Starter, Pro, Enterprise | 31% of accounts are on a paid plan | 9.3K accounts in total |
| Revenue by Region | Q2 2025 · external names only | $225K of $334K comes from the two largest regions | Recognized revenue, in US dollars |

[See the scenarios for Circular charts finish drawing and labels identify their slices](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

This example tracks the category and share. This example shares `ChartStory`. Kit has no separate PieChart registration. Compare Traffic Sources, Browser Share, Plan Mix and Revenue by Region. Check the gaps between the Plan Mix slices.

## Scenarios

```gherkin
Feature: Compare shares of a total

  Rule: Each pie card retains its category labels or legend

    Scenario: B4 — I compare Traffic Sources and Browser Share
      Given the pie examples are available
      When I compare Traffic Sources and Browser Share
      Then the first uses a disk and the second uses a ring

    Scenario: B5 — I open Revenue by Region in the pie group
      Given the pie group is open
      When I open Revenue by Region in the pie group
      Then each labeled slice identifies its region
```

<a id="scenario-reference-1"></a>

### Kit reference – Circular charts finish drawing and labels identify their slices

```gherkin
Rule: Circular charts finish drawing and labels identify their slices
Scenario: Finish the four circular charts
  Given the circular cards are in view
  When I activate Replay
  Then the sectors sweep clockwise from twelve o’clock
  And the region names fade in during the last 30% of the sweep
  And the opening gap closes on Traffic Sources, Browser Share and Revenue by Region
  And Plan Mix retains a gap of 0.04 radians between neighboring sectors
  And Browser Share keeps 63% centered above Chrome inside its ring
  And Plan Mix keeps its center empty

Scenario: Follow the region labels to the correct slices
  Given the regional chart has finished drawing
  And N. America sits to the right
  And Middle East, LatAm, APAC and Europe run down the left in that order
  When I point inside the Europe sector
  Then the tooltip identifies Europe with revenue 96200
  And the sector moves outward by six pixels
  And each other sector retains 65% of its original opacity
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare Traffic Sources and Browser Share | the first uses a disk and the second uses a ring |
| B5 | I open Revenue by Region in the pie group | each labeled slice identifies its region |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Each pie card retains its category labels or legend.

## Invariants

I1. A share uses the total across all sources.
I2. Repeating an observation leaves the category and share unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

### Move between sectors

[Compare the circular charts](../../../design/explorer-review/reference/light/13-chart-page2.jpg).

```gherkin
Rule: Each sector moves independently on selection and release
Scenario: Move between regional sectors
  Given I see all sectors in Revenue by Region
  When I point to Europe
  Then its outer edge extends by six points
  And the other sectors fade to 65 percent of their original opacity
  When I move to another sector
  Then the previous sector returns while the new sector extends
  When I leave the plot
  Then all sectors return to their original sizes and colors
```

The hole and the spaces between sectors do not select a value.
