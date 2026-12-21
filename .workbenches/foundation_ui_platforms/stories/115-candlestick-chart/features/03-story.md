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

### Inspect a day between axis labels

These live readings use the 953 × 1038 light Mac window.
Read Open, High, Low and Close in that order under the date. Align amounts at the right.
All four swatches follow the direction of the session. A vertical band marks the session.

| Card | Date | Open | High | Low | Close | Swatches |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| Daily | Jul 25 | $187.45 | $188.32 | $185.14 | $185.97 | Red |
| Every tenth label | Jun 6 | $189.83 | $190.63 | $188.50 | $190.42 | Green |

[See the scenarios for Sparse date labels leave intermediate candles available for inspection](#scenario-reference-1).

On Daily, the Jul 25 box opens to the left of the final candle. Its closing value matches the footnote.


### Locate the penultimate session

The [last full candle row](../../../design/explorer-review/reference/light/13-chart-page17.jpg) shows the pointer on Jul 24.
All four subtitles begin “Jun 2 – Jul 25 2025 · ”. Append Daily, Narrow bodies, Wide bodies or Every tenth label.
The first three axes show Jun 6, Jun 13, Jun 20, Jun 27, Jul 4, Jul 11, Jul 18 and Jul 25.
The last shows Jun 13, Jun 27, Jul 11 and Jul 25.

[See the scenarios for An unlabeled candle can be inspected before Jul 25](#scenario-reference-2).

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

<a id="scenario-reference-1"></a>

### Kit reference – Sparse date labels leave intermediate candles available for inspection

```gherkin
Rule: Sparse date labels leave intermediate candles available for inspection
Scenario: Inspect the fifth session with sparse labels
  Given Every tenth label prints Jun 13, Jun 27, Jul 11 and Jul 25
  When I point to the fifth candle
  Then the box shows Jun 6 and the four green values above
  And the time axis retains its original four labels
```

<a id="scenario-reference-2"></a>

### Kit reference – An unlabeled candle can be inspected before Jul 25

```gherkin
Rule: An unlabeled candle can be inspected before Jul 25
Scenario: Inspect the candle immediately before Jul 25
  Given the Every tenth label card shows four date labels
  When I point to the second candle from the right
  Then the vertical guide crosses Jul 24
  And the box opens to its left above the axis
  And four green markers precede Open $188.19, High $189.71, Low $186.16 and Close $188.27
  And the final red candle remains visible on the right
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
