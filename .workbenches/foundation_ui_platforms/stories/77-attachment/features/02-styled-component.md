# Attachment — Styled component

## Context

The themed view presents the draft file and its current upload attempt. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Composer, Lifecycle, Preview card, Sizes](../../../design/explorer-review/reference/light/05-attachment.jpg)](../../../design/explorer-review/reference/light/05-attachment.jpg)

Light theme. Composer, Lifecycle, Preview card, Sizes. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

An upload failed next to an active upload. I compare the failed tile with an upload at 62 percent. Check that the failed tile offers Retry and the active tile shows 62 percent.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare the failed tile with an upload at 62 percent. The failed tile offers Retry and the active tile shows 62 percent.
- L2. When I inspect its controls, Remove remains available without a network retry command.

## Invariants

- I1. Only network failures offer Retry.

## Scenarios

```gherkin
Feature: Attachment — Styled component
  Rule: Only network failures offer Retry
    Scenario: Remove a failed upload safely
      Given an upload failed next to an active upload
      When I compare the failed tile with an upload at 62 percent
      Then the failed tile offers Retry and the active tile shows 62 percent

    Scenario: The image exceeds the size limit
      Given the image exceeds the 20 MB limit
      When I inspect its controls
      Then Remove remains available without a network retry command
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: A late upload result cannot restore a removed attachment

    Scenario: Ignore late success after removal during retry
      Given the file "plan.txt" failed to upload and a retry is in progress
      When I remove "plan.txt"
      And the retry returns success for "plan.txt"
      Then "plan.txt" is absent from the attachment list
      And no upload success announcement occurs
```
<!-- supplemental-cases-end -->

## Verification

Use the [section dimensions](../checks/04-acceptance/visuals.md). Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
