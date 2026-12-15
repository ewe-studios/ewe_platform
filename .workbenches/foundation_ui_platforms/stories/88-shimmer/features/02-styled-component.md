# Shimmer — Styled component

## Context

The themed view presents the label and its replay count. These scenarios describe proposed Foundation outcomes.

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
    Scenario: Replay a single sweep
      Given the animated label wraps across two lines
      When I enable reduced motion on a wrapping label
      Then the highlight stops and the text keeps its line breaks

    Scenario: The label spans two lines
      Given the label spans two lines
      When I disable animation
      Then the text does not collapse onto a single line
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 65-shimmer](../../../design/explorer-review/reference/light/65-shimmer.jpg)
