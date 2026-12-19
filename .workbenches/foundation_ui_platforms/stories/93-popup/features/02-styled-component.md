# Popup — Styled component

## Context

The themed view presents the anchor and the available window area. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![popup in the Kit gallery, 52-popover with light theme](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

popup in the Kit gallery, 52-popover with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Actions

The popup uses a leading corner. I reverse the reading direction away from the boundary. Check that the leading corner moves from left to right.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I reverse the reading direction away from the boundary. The leading corner moves from left to right.
- L2. When I request placement below it, the panel adjusts without hiding its commands.

## Invariants

- I1. The adjusted position preserves access to the commands.

## Scenarios

```gherkin
Feature: Popup — Styled component
  Rule: The adjusted position preserves access to the commands
    Scenario: Keep a popup in bounds
      Given the popup uses a leading corner
      When I reverse the reading direction away from the boundary
      Then the leading corner moves from left to right

    Scenario: The window has no space below the anchor
      Given the window has no space below the anchor
      When I request placement below it
      Then the panel adjusts without hiding its commands
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
