# Feature: RadarChart — Styled component

## Context

This example tracks the dimension and product score. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

Plan Mix and Revenue by Region above the four radar cards. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare two product profiles

  Rule: Greater scores lie farther out on a common scale

    Scenario: B3 — I compare both profiles on that spoke
      Given Alpha scores 3 and Beta scores 5 on one spoke
      When I compare both profiles on that spoke
      Then the Beta point lies farther from the center
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare both profiles on that spoke | the Beta point lies farther from the center |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Greater scores lie farther out on a common scale.

## Invariants

I1. Scores belong to one product and dimension.
I2. Repeating an observation leaves the dimension and product score unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
