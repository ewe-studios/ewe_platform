# Feature: PieChart — Styled component

## Context

This example tracks the category and share. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Visitors above Traffic Sources and Browser Share, with the next row below](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

Visitors above Traffic Sources and Browser Share, with the next row below. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare shares of a total

  Rule: An inner radius opens the center without changing shares

    Scenario: B3 — I compare a disk with a ring
      Given the same shares fit a disk or a ring
      When I compare a disk with a ring
      Then the ring leaves its center open and the disk fills it
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare a disk with a ring | the ring leaves its center open and the disk fills it |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. An inner radius opens the center without changing shares.

## Invariants

I1. A share uses the total across all sources.
I2. Repeating an observation leaves the category and share unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
