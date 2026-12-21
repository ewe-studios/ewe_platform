# Skeleton — Styled component

## Context

The themed view presents the loading state and its replacement content. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Text, Card](../../../design/explorer-review/reference/light/67-skeleton.jpg)](../../../design/explorer-review/reference/light/67-skeleton.jpg)

Light theme. Text, Card. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The profile is still loading. I inspect the loading profile in the text example. Check that a round shape precedes a full line and a shorter line.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I inspect the loading profile in the text example. A round shape precedes a full line and a shorter line.
- L2. When I inspect the final card, no loading shape remains beside the profile.

## Invariants

- I1. A loading shape never receives focus.

## Scenarios

```gherkin
Feature: Skeleton — Styled component
  Rule: A loading shape never receives focus
    Scenario: Inspect the loading profile
      Given the profile is still loading
      When I inspect the loading profile in the text example
      Then a round shape precedes a full line and a shorter line

    Scenario: The profile has loaded
      Given the profile has loaded
      When I inspect the final card
      Then no loading shape remains beside the profile
```

## Verification

Use the [Text image](../../../design/explorer-review/reference/light/67-skeleton.jpg) for loading only. The loaded profile belongs to the separate Foundation fixture.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
