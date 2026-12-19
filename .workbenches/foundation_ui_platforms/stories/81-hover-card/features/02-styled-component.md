# HoverCard — Styled component

## Context

The themed view presents the trigger and its delayed preview. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Rich Content, Long Content, Timing, Position](../../../design/explorer-review/reference/light/33-hovercard.jpg)](../../../design/explorer-review/reference/light/33-hovercard.jpg)

Light theme. Default, Rich Content, Long Content, Timing, Position. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The long documentation card is open. I scroll the long card to its final line. Check that I see “See API reference” and the page keeps its position.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I scroll the long card to its final line. The last line is visible and the page keeps its position.
- L2. When I dismiss the card, the parent page retains its original scroll position.

- L3. The documentation body spans 440 pixels. Its height stops at 180 pixels. Only the body scrolls.
- L4. Top anchors put the card below its trigger. Bottom anchors put it above. The styled gap is four pixels.

## Invariants

- I1. The card owns its own scroll position.

## Scenarios

```gherkin
Feature: HoverCard — Styled component
  Rule: The card owns its own scroll position
    Scenario: Read a long preview
      Given the long documentation card is open
      When I scroll the long card to its final line
      Then I see “See API reference” and the page keeps its position

    Scenario: The card is scrolled to its last line
      Given the card is scrolled to its last line
      When I dismiss the card
      Then the parent page retains its original scroll position
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
