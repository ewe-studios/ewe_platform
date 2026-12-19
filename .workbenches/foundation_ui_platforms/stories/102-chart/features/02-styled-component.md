# Feature: Chart — Styled component

## Context

This example tracks the series and summary. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/light/13-chart.jpg)](../../../design/explorer-review/reference/light/13-chart.jpg)

Light theme. Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read values across chart families

  Rule: The sign determines the side of zero

    Scenario: B3 — I compare the surplus and deficit bars
      Given the cash flow includes both signs
      When I compare the surplus and deficit bars
      Then the bars extend on opposite sides of zero
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the surplus and deficit bars | the bars extend on opposite sides of zero |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The sign determines the side of zero.

## Invariants

I1. Each summary follows its own series.
I2. Repeating an observation leaves the series and summary unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

## Sign and placement

Compare [Net Cash Flow](../checks/04-acceptance/visuals.md#4-bars) at panel widths 607 and 608.
January rises 9,000 above zero. June falls 900 below zero. August falls 600 below zero.
Reject a second baseline or a change of sign after resizing.
