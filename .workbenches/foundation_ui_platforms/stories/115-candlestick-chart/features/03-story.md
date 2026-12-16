# Feature: CandlestickChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 33–36 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
The Daily and Narrow bodies examples precede Wide bodies and Every tenth label. All four show the same 40 sessions.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![All four candle examples below the area group](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

![Revenue comparison and intraday area above the first two candle cards](../../../design/explorer-review/reference/light/13-chart-page15.jpg)

![Final candles above both annual income statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg)
<!-- shared-kit-end -->

## Context

This example tracks the session and four prices. This example shares `ChartStory`. Kit has no separate CandlestickChart registration. Compare body ratios 0.5, 0.8 and 1.0. Compare label intervals of five and ten sessions.

## Scenarios

```gherkin
Feature: Read daily price ranges

  Rule: Date spacing leaves the session count unchanged

    Scenario: B4 — I compare Daily and Every tenth label
      Given the candle cards share 40 sessions
      When I compare Daily and Every tenth label
      Then the second card shows fewer dates for the same 40 sessions

    Scenario: B5 — I inspect the closing summary
      Given the final daily session has a closing price
      When I inspect the closing summary
      Then the closing value matches the last session
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare Daily and Every tenth label | the second card shows fewer dates for the same 40 sessions |
| B5 | I inspect the closing summary | the closing value matches the last session |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Date spacing leaves the session count unchanged.

## Invariants

I1. Each session retains its four quoted prices.
I2. Repeating an observation leaves the session and four prices unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
