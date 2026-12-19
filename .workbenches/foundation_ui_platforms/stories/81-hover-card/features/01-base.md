# HoverCard — Base behavior

## Context

The headless example tracks the trigger and its delayed preview without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Rich Content, Long Content, Timing, Position](../../../design/explorer-review/reference/light/33-hovercard.jpg)](../../../design/explorer-review/reference/light/33-hovercard.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

The pointer opens a documentation card. I move from the link into its card. Check that the card stays open during the crossing.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I move from the link into its card. The card stays open during the crossing.
- L2. When I leave a slow trigger before its opening delay expires, no card appears after the delay.

- L3. A continuous hover opens the default card after 600 milliseconds. Leaving both regions closes it after 300 milliseconds.
- L4. Fast uses 200 and 100 milliseconds. Slow uses 1000 and 500 milliseconds for opening and closing.

## Invariants

- I1. The card owns its own scroll position.

## Scenarios

```gherkin
Feature: HoverCard — Base behavior
  Rule: The card owns its own scroll position
    Scenario: Read a long preview
      Given the pointer opens a documentation card
      When I move from the link into its card
      Then the card stays open during the crossing

    Scenario: The slow trigger is idle
      Given the slow trigger is idle
      When I leave a slow trigger before its opening delay expires
      Then no card appears after the delay

    Scenario: Use the Base showcase for HoverCard
      Given the gpui-base preview is open
      When I move into the preview
      Then the card keeps G, gpui-base, @gpui-base and “Unstyled primitives for GPUI.” visible
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
