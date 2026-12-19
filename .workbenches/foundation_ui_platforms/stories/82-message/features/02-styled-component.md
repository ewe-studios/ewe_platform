# Message — Styled component

## Context

The themed view presents the message and its attached file. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Alignment, Avatar, Header and footer, Actions](../../../design/explorer-review/reference/light/45-message.jpg)](../../../design/explorer-review/reference/light/45-message.jpg)

Light theme. Alignment, Avatar, Header and footer, Actions. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The second message is aligned at End. I reverse the reading direction. Check that its avatar and actions move with its text to the left.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I reverse the reading direction. Its avatar and actions move with its text to the left.
- L2. When I reverse the reading direction, neither action moves to the other message.

## Invariants

- I1. Direction changes keep each action with its message.

## Scenarios

```gherkin
Feature: Message — Styled component
  Rule: Direction changes keep each action with its message
    Scenario: Mirror the outgoing row
      Given the second message is aligned at End
      When I reverse the reading direction
      Then its avatar and actions move with its text to the left

    Scenario: Two messages have distinct actions
      Given two messages have distinct actions
      When I reverse the reading direction
      Then neither action moves to the other message
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
