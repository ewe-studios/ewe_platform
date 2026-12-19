# Skeleton — Base behavior

## Context

The headless example tracks the loading state and its replacement content without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Text, Card](../../../design/explorer-review/reference/light/67-skeleton.jpg)](../../../design/explorer-review/reference/light/67-skeleton.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A profile card waits for content. The profile arrives. Check that the profile replaces all loading shapes in reading order.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. The profile arrives. The profile replaces all loading shapes in reading order.
- L2. When I press Tab while only loading shapes exist, focus skips every loading shape.

## Invariants

- I1. A loading shape never receives focus.

## Scenarios

```gherkin
Feature: Skeleton — Base behavior
  Rule: A loading shape never receives focus
    Scenario: Read a loaded profile
      Given a profile card waits for content
      When the profile arrives
      Then the profile replaces all loading shapes in reading order

    Scenario: Profile data has yet to arrive
      Given profile data has yet to arrive
      When I press Tab while only loading shapes exist
      Then focus skips every loading shape
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
