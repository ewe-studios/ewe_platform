# Sheet — Styled component

## Context

The themed view presents the open panel and its logical edge. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Placement, Scrollable Sheet, Focus back test](../../../design/explorer-review/reference/light/64-sheet.jpg)](../../../design/explorer-review/reference/light/64-sheet.jpg)

Light theme. Placement, Scrollable Sheet, Focus back test. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The sheet uses the logical end edge. I switch the end placement from left-to-right to right-to-left text. Check that the panel moves from the right edge to the left edge.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I switch the end placement from left-to-right to right-to-left text. The panel moves from the right edge to the left edge.
- L2. When I reverse the reading direction, no sheet or backdrop appears.

## Invariants

- I1. The sheet keeps the same opener across direction changes.

## Scenarios

```gherkin
Feature: Sheet — Styled component
  Rule: The sheet keeps the same opener across direction changes
    Scenario: Move a logical end sheet
      Given the sheet uses the logical end edge
      When I switch the end placement from left-to-right to right-to-left text
      Then the panel moves from the right edge to the left edge

    Scenario: The settings sheet is closed
      Given the settings sheet is closed
      When I reverse the reading direction
      Then no sheet or backdrop appears

  Rule: Physical placements retain their edge
    Scenario: Open the right form
      Given I use right-to-left text in the gallery
      When I activate Right Sheet...
      Then the form occupies the rightmost 400 pixels below the title bar
      And Close follows the title in reading order
```

[Source dimensions and visual checks](../checks/04-acceptance/visuals.md)

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
