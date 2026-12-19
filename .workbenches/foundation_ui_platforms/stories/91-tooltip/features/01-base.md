# Tooltip — Base behavior

## Context

The headless example tracks the trigger and its pending hint without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description)](../../../design/explorer-review/reference/light/82-tooltip.jpg)](../../../design/explorer-review/reference/light/82-tooltip.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A hint belongs to the first of two controls. I move to the second control during the grace period. Check that only the second hint remains.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I move to the second control during the grace period. Only the second hint remains.
- L2. When the removed trigger reaches its delayed opening time, no orphan hint appears.

## Invariants

- I1. A hint requires a live trigger.

## Scenarios

```gherkin
Feature: Tooltip — Base behavior
  Rule: A hint requires a live trigger
    Scenario: Move from one trigger to another
      Given a hint belongs to the first of two controls
      When I move to the second control during the grace period
      Then only the second hint remains

    Scenario: I remove the trigger before its delay expires
      Given I remove the trigger before its delay expires
      When the removed trigger reaches its delayed opening time
      Then no orphan hint appears

    Scenario: Use the Base showcase for Tooltip
      Given the command hint is visible
      When I leave its trigger
      Then the hint closes and the trigger keeps the name Command menu
```

## Timing

Kit starts with a 500 millisecond delay and a 300 millisecond grace period.
Immediate overrides the delay with zero. Slow overrides it with one second.
Cancel pending work when a trigger leaves. A direct move from an open hint skips the new delay.

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
