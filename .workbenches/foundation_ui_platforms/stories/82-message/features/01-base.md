# Message — Base behavior

## Context

The headless example tracks the message and its attached file without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Alignment, Avatar, Header and footer, Actions](../../../design/explorer-review/reference/light/45-message.jpg)](../../../design/explorer-review/reference/light/45-message.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

One conversation contains two messages and an unsent draft. I retry a failed file on the second message. Check that only that file receives one retry request.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I retry a failed file on the second message. Only that file receives one retry request.
- L2. When I move past Retry without activating it, no retry starts and both messages remain.

## Invariants

- I1. A retry cannot change an unrelated draft.

## Scenarios

```gherkin
Feature: Message — Base behavior
  Rule: A retry cannot change an unrelated draft
    Scenario: Retry a file on the intended message
      Given one conversation contains two messages and an unsent draft
      When I retry a failed file on the second message
      Then only that file receives one retry request

    Scenario: Focus is on the retry command
      Given focus is on the retry command
      When I move past Retry without activating it
      Then no retry starts and both messages remain
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
