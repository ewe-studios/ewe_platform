# Feature: CandlestickChart — Base

## Context

This example tracks the session and four prices. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![All four candle examples below the area group](../../../design/explorer-review/reference/light/13-chart-page16.jpg)](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read daily price ranges

  Rule: Each session retains its four quoted prices

    Scenario: B1 — I read the range
      Given a session opens at 10, reaches 14 and 9, and closes at 12
      When I read the range
      Then the low is 9 and the high is 14

    Scenario: B2 — I change the body width
      Given the session opens at 10 and closes at 12
      When I change the body width
      Then the opening and closing prices remain 10 and 12
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I read the range | the low is 9 and the high is 14 |
| B2 | I change the body width | the opening and closing prices remain 10 and 12 |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Each session retains its four quoted prices.

## Invariants

I1. Each session retains its four quoted prices.
I2. Repeating an observation leaves the session and four prices unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
