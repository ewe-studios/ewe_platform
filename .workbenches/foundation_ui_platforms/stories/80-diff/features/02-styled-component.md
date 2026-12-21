# Diff — Styled component

## Context

Use one scroll view with pinned headings. Reset horizontal scrolling on mode changes. Compare the light reference at 1141 by 1399 pixels.

<!-- story-kit-preview-start -->
[![Light theme. Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment](../../../design/explorer-review/reference/light/24-diff.jpg)](../../../design/explorer-review/reference/light/24-diff.jpg)

Light theme. Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

I choose Split. I choose Unified.

## Scope

[Story and examples](../STORY.md) · [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) · [Detailed cases](03-story.md#scenarios)

## Laws

- L1. The display preserves the selected source and its side.
- L2. No change marks appear beside the source when I choose Source file.

## Invariants

- I1. Display options never edit the supplied text.

## Scenarios

```gherkin
Feature: Diff — Styled component
  Rule: The display preserves the selected source and its side.
    Scenario: Compare the delay
      Given I select modified line 21 in Unified
      When I choose Split
      Then the two delay expressions align and the review stays below the modified line

    Scenario: Read unchanged code
      Given I read Source file in Split
      When I choose Unified
      Then no change marks appear beside the source
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
