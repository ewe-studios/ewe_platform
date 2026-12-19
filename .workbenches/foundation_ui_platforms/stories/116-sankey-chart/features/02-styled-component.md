# Feature: SankeyChart — Styled component

## Context

This example tracks the source, destination and amount. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Final candles above both annual income statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg)](../../../design/explorer-review/reference/light/13-chart-page17.jpg)

Final candles above both annual income statements. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Trace a flow between accounts

  Rule: Ribbon width increases with the amount on a shared scale

    Scenario: B3 — I compare the two ribbons
      Given costs take 60 while profit takes 40
      When I compare the two ribbons
      Then the costs ribbon is wider and both ribbons meet their named destinations
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the two ribbons | the costs ribbon is wider and both ribbons meet their named destinations |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Ribbon width increases with the amount on a shared scale.

## Invariants

I1. Every flow connects a specific source and destination.
I2. Repeating an observation leaves the source, destination and amount unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
