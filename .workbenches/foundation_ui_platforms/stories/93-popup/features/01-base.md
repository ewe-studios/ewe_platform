# Popup — Base behavior

## Context

The headless example tracks the anchor and the available window area without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![popup in the Kit gallery, 52-popover with light theme](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A leading corner anchors a popup near the window edge. I open the popup. Check that its content fits within the available window.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I open the popup. Its content fits within the available window.
- L2. When I request placement at the clipped corner, the adjusted panel keeps its commands inside the window.

## Invariants

- I1. The adjusted position preserves access to the commands.

## Scenarios

```gherkin
Feature: Popup — Base behavior
  Rule: The adjusted position preserves access to the commands
    Scenario: Keep a popup in bounds
      Given a leading corner anchors a popup near the window edge
      When I open the popup
      Then its content fits within the available window

    Scenario: The anchor touches the right edge
      Given the anchor touches the right edge
      When I request placement at the clipped corner
      Then the adjusted panel keeps its commands inside the window
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
