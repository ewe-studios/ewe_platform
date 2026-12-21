# Toast — Base behavior

## Context

The headless example tracks the notice key and remaining time without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![toast in the Kit gallery, 48-notification with light theme](../../../design/explorer-review/reference/light/48-notification.jpg)](../../../design/explorer-review/reference/light/48-notification.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A temporary notice has a key and an expiry delay. I send the same key again. Check that one notice remains for that key.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I send the same key again. One notice remains for that key.
- L2. When the expiry time passes while the stack stays paused, the notice does not disappear.

## Invariants

- I1. Paused time never consumes the remaining delay.

## Scenarios

```gherkin
Feature: Toast — Base behavior
  Rule: Paused time never consumes the remaining delay
    Scenario: Pause a temporary notice
      Given a temporary notice has a key and an expiry delay
      When I send the same key again
      Then one notice remains for that key

    Scenario: I pause a notice before it expires
      Given I pause a notice before it expires
      When the expiry time passes while the stack stays paused
      Then the notice does not disappear
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
