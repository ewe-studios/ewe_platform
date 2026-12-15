# TouchSelection — Styled component

## Context

The themed view presents the selected range and its visible handles. These scenarios describe proposed Foundation outcomes.

## Actions

Both handles bound a two-word selection. I scroll the leading end outside the visible area. Check that only the trailing handle remains visible and the selected range stays intact.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I scroll the leading end outside the visible area. Only the trailing handle remains visible and the selected range stays intact.
- L2. When I inspect the edge of the field, no extra handle appears at that edge.

## Invariants

- I1. Scrolling never changes the selected text.

## Scenarios

```gherkin
Feature: TouchSelection — Styled component
  Rule: Scrolling never changes the selected text
    Scenario: Adjust text selection by touch
      Given both handles bound a two-word selection
      When I scroll the leading end outside the visible area
      Then only the trailing handle remains visible and the selected range stays intact

    Scenario: One end lies outside the visible area
      Given one end lies outside the visible area
      When I inspect the edge of the field
      Then no extra handle appears at that edge
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 36-input-visual-only-page2](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg) · [light 36-input-visual-only-page3](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg) · [light 36-input-visual-only](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)
