# Toast — Styled component

## Context

The themed view presents the notice key and remaining time. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![toast in the Kit gallery, 48-notification with light theme](../../../design/explorer-review/reference/light/48-notification.jpg)](../../../design/explorer-review/reference/light/48-notification.jpg)

toast in the Kit gallery, 48-notification with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Actions

A notice has time left before expiry. I pause the visible stack. Check that the current notice stays readable in its original position.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I pause the visible stack. The current notice stays readable in its original position.
- L2. When I inspect the stack, its text remains visible without a duplicate.

## Invariants

- I1. Paused time never consumes the remaining delay.

## Scenarios

```gherkin
Feature: Toast — Styled component
  Rule: Paused time never consumes the remaining delay
    Scenario: Pause a temporary notice
      Given a notice has time left before expiry
      When I pause the visible stack
      Then the current notice stays readable in its original position

    Scenario: A notice remains paused beyond its original delay
      Given a notice remains paused beyond its original delay
      When I inspect the stack
      Then its text remains visible without a duplicate
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
