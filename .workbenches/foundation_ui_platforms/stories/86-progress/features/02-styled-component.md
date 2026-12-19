# Progress — Styled component

## Context

The themed view presents the upload and its reported value. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Upload, Circular](../../../design/explorer-review/reference/light/53-progress.jpg)](../../../design/explorer-review/reference/light/53-progress.jpg)

Light theme. Upload, Circular. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

Both indicators represent one upload. I inspect both indicators at 60 percent. Check that both fills and both accessible values indicate 60 percent.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I inspect both indicators at 60 percent. Both fills and both accessible values indicate 60 percent.
- L2. When I inspect both shapes, neither shape announces zero percent.

## Invariants

- I1. A task without a known value exposes no percentage.

## Scenarios

```gherkin
Feature: Progress — Styled component
  Rule: A task without a known value exposes no percentage
    Scenario: Read upload progress
      Given both indicators represent one upload
      When I inspect both indicators at 60 percent
      Then both fills and both accessible values indicate 60 percent

    Scenario: The upload has no numeric estimate
      Given the upload has no numeric estimate
      When I inspect both shapes
      Then neither shape announces zero percent
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
