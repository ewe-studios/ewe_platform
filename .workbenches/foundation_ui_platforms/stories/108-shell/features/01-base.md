# Feature: Shell — Base

## Context

This example tracks the feed and board snapshots. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare live and paused prices

  Rule: A feed choice replaces the previous choice

    Scenario: B1 — I select the faster quote feed
      Given the desktop market board uses a live feed
      When I select the faster quote feed
      Then one feed becomes active

    Scenario: B2 — I select that feed again
      Given the faster feed is active
      When I select that feed again
      Then the board count stays unchanged
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select the faster quote feed | one feed becomes active |
| B2 | I select that feed again | the board count stays unchanged |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A feed choice replaces the previous choice.

## Invariants

I1. A feed choice replaces the previous choice.
I2. Reading a paused board preserves its frozen prices until the board resumes.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Feed observations

A tick updates all ten quotes. Off and repaint alone preserve tick, price and volume.
Selecting Quotes · 16 ms twice leaves one timer. At 15 milliseconds the tick remains zero. At 16 it becomes one.
[Watch and feed cases](03-story.md#scenarios)
