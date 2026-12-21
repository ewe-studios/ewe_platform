# MessageScroller — Base behavior

## Context

The headless example tracks the conversation and its visible row without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Conversation, Streaming responses](../../../design/explorer-review/reference/light/46-messagescroller.jpg)](../../../design/explorer-review/reference/light/46-messagescroller.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

I am reading the first message above the latest response. Another part of the latest response arrives. Check that the first message keeps its position and only one response grows.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. Another part of the latest response arrives. The first message keeps its position and only one response grows.
- L2. When another part arrives before I choose Jump to latest, the view stays on the first message.

## Invariants

- I1. Only a request to follow can move a reader away from an earlier row.

## Scenarios

```gherkin
Feature: MessageScroller — Base behavior
  Rule: Only a request to follow can move a reader away from an earlier row
    Scenario: Read earlier replies during a stream
      Given I am reading the first message above the latest response
      When another part of the latest response arrives
      Then the first message keeps its position and only one response grows

    Scenario: I am reading the first message during a stream
      Given I am reading the first message during a stream
      When another part arrives before I choose Jump to latest
      Then the view stays on the first message
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
