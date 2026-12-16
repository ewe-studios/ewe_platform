# Feature: RadarChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 6–9 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Read Product Score and Alpha vs Beta above Review Grades and Beta Profile.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

![Monthly Revenue and regional bars above Visitors by Device and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
<!-- shared-kit-end -->

## Context

This example tracks the dimension and product score. This example shares `ChartStory`. Kit has no separate RadarChart registration. Compare Product Score, Alpha vs Beta, Review Grades and Beta Profile. Check the dots on Review Grades.

## Scenarios

```gherkin
Feature: Compare two product profiles

  Rule: The profile style distinguishes comparisons from an outline

    Scenario: B4 — I open Alpha vs Beta
      Given the profile cards use two products
      When I open Alpha vs Beta
      Then two filled profiles share the labeled spokes

    Scenario: B5 — I open Beta Profile
      Given the radar group is open
      When I open Beta Profile
      Then the outline has no visible interior fill
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Alpha vs Beta | two filled profiles share the labeled spokes |
| B5 | I open Beta Profile | the outline has no visible interior fill |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The profile style distinguishes comparisons from an outline.

## Invariants

I1. Scores belong to one product and dimension.
I2. Repeating an observation leaves the dimension and product score unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
