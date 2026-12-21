# Feature: Carousel — Base

## Context

This example tracks the ordered items and current position. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Basic, Custom controls, Multiple items heading and description](../../../design/explorer-review/reference/light/12-carousel.jpg)](../../../design/explorer-review/reference/light/12-carousel.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Move through a collection

  Rule: A bounded Previous or Next action moves at most one position

    Scenario: B1 — I choose Next
      Given the first of three items is active
      When I choose Next
      Then the second item becomes active

    Scenario: B2 — I try Next at the last item without looping
      Given the bounded collection shows item three of three
      When I try Next at the last item without looping
      Then the last item stays active
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I choose Next | the second item becomes active |
| B2 | I try Next at the last item without looping | the last item stays active |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A bounded Previous or Next action moves at most one position.

## Invariants

I1. A bounded Previous or Next action moves at most one position.
I2. Repeating an observation leaves the ordered items and current position unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery comparison

Stop at the last full window. Multiple items stops at 3–5. Vertical stops at 2–3. Only Looping wraps.
Ignore keys on the other axis. Home, End and page choices can skip positions.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](03-story.md#scenarios)
