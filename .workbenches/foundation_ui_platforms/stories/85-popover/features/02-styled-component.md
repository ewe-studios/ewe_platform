# Popover — Styled component

## Context

The themed view presents the trigger and its temporary form. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

Light theme. Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

A trigger sits near the window edge. I open a popover near the window boundary. Check that the body and dismissal control stay within reach.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I open a popover near the window boundary. The body and dismissal control stay within reach.
- L2. When I open the anchored panel, the bottom controls remain reachable without clipping.

## Invariants

- I1. Dismissing the form cannot submit its data.

## Scenarios

```gherkin
Feature: Popover — Styled component
  Rule: Dismissing the form cannot submit its data
    Scenario: Close a temporary form
      Given a trigger sits near the window edge
      When I open a popover near the window boundary
      Then the body and dismissal control stay within reach

    Scenario: The window has little space below the trigger
      Given the window has little space below the trigger
      When I open the anchored panel
      Then the bottom controls remain reachable without clipping
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

Compare the [section layouts and popup styles](../checks/04-acceptance/visuals.md) in both modes. Only the initial light view has a Kit capture.
