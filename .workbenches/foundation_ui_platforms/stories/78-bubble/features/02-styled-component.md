# Bubble — Styled component

## Context

The themed view presents the reply and its reaction count. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Reactions, Group](../../../design/explorer-review/reference/light/09-bubble.jpg)](../../../design/explorer-review/reference/light/09-bubble.jpg)

Light theme. Variants, Alignment, Reactions, Group. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The reaction sits at the logical end. I switch to right-to-left text. Check that the reaction moves to the left edge of the same reply.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I switch to right-to-left text. The reaction moves to the left edge of the same reply.
- L2. When I restore the original direction, the reaction returns to its original side without changing its count.

## Invariants

- I1. The application supplies the reaction count.

## Scenarios

```gherkin
Feature: Bubble — Styled component
  Rule: The application supplies the reaction count
    Scenario: React to a single reply
      Given the reaction sits at the logical end
      When I switch to right-to-left text
      Then the reaction moves to the left edge of the same reply

    Scenario: The reaction has moved after a direction change
      Given the reaction has moved after a direction change
      When I restore the original direction
      Then the reaction returns to its original side without changing its count
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Direction evidence

Keep this manual check open. The two Kit images show left-to-right text only.
Record the reply and its end reaction before the change, after switching direction and after restoration.
Compare both edges and the count each time. A different reply on the opposite edge cannot prove this change.
