# Shimmer — Styled component

## Context

The themed view presents the label and its replay count. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Duration, Spread, Direction, Play once](../../../design/explorer-review/reference/light/65-shimmer.jpg)](../../../design/explorer-review/reference/light/65-shimmer.jpg)

Light theme. Default, Color, Duration, Spread, Direction, Play once. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The animated label wraps across two lines. I enable reduced motion on a wrapping label. Check that the highlight stops and the text keeps its line breaks.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I enable reduced motion on a wrapping label. The highlight stops and the text keeps its line breaks.
- L2. When I disable animation, the text does not collapse onto a single line.

## Invariants

- I1. Animation never replaces the label text.

## Scenarios

```gherkin
Feature: Shimmer — Styled component
  Rule: Animation never replaces the label text
    Scenario: Keep line breaks when motion stops
      Given the animated label wraps across two lines
      When I enable reduced motion on a wrapping label
      Then the highlight stops and the text keeps its line breaks

    Scenario: The label spans two lines
      Given the label spans two lines
      When I disable animation
      Then the text does not collapse onto a single line
```

## Verification

Check each [section layout](../checks/04-acceptance/visuals.md). Measure the 24 rem wrapping region at wide and narrow widths.
Compare the line breaks before and after reduced motion. Check that only the processing title moves in Attachment.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
