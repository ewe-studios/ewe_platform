# Feature: CandlestickChart — Styled component

## Context

This example tracks the session and four prices. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![All four candle examples below the area group](../../../design/explorer-review/reference/light/13-chart-page16.jpg)](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

All four candle examples below the area group. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read daily price ranges

  Rule: Body width leaves the high and low unchanged

    Scenario: B3 — I compare narrow and wide bodies
      Given both cards use the same sessions
      When I compare narrow and wide bodies
      Then the widths differ and the wicks reach the same extremes
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare narrow and wide bodies | the widths differ and the wicks reach the same extremes |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Body width leaves the high and low unchanged.

## Invariants

I1. Each session retains its four quoted prices.
I2. Repeating an observation leaves the session and four prices unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
