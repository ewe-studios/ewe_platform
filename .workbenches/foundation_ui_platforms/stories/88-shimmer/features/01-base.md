# Shimmer — Base behavior

## Context

The headless example tracks the label and its replay count without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Duration, Spread, Direction, Play once](../../../design/explorer-review/reference/light/65-shimmer.jpg)](../../../design/explorer-review/reference/light/65-shimmer.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A label has completed its single sweep. I request one replay. Check that one new sweep starts and then stops.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I request one replay. One new sweep starts and then stops.
- L2. When I request replay with reduced motion enabled, the label stays visible without movement.

## Invariants

- I1. Animation never replaces the label text.

## Scenarios

```gherkin
Feature: Shimmer — Base behavior
  Rule: Animation never replaces the label text
    Scenario: Replay a single sweep
      Given a label has completed its single sweep
      When I request one replay
      Then one new sweep starts and then stops

    Scenario: The reader requests reduced motion
      Given the reader requests reduced motion
      When I request replay with reduced motion enabled
      Then the label stays visible without movement
```

## Verification

Keep the initial single sweep separate from the repeating labels. Each Replay changes only the single sweep identity.
Check the four-second cycle counts and both directions. Suppress motion when the reader requests it.

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
