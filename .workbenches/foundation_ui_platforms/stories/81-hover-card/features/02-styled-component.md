# HoverCard — Styled component

## Context

The themed view presents the trigger and its delayed preview. These scenarios describe proposed Foundation outcomes.

## Actions

The long documentation card is open. I scroll the long card to its final line. Check that the last line is visible and the page keeps its position.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I scroll the long card to its final line. The last line is visible and the page keeps its position.
- L2. When I dismiss the card, the parent page retains its original scroll position.

## Invariants

- I1. The card owns its own scroll position.

## Scenarios

```gherkin
Feature: HoverCard — Styled component
  Rule: The card owns its own scroll position
    Scenario: Read a long preview
      Given the long documentation card is open
      When I scroll the long card to its final line
      Then the last line is visible and the page keeps its position

    Scenario: The card is scrolled to its last line
      Given the card is scrolled to its last line
      When I dismiss the card
      Then the parent page retains its original scroll position
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 33-hovercard](../../../design/explorer-review/reference/light/33-hovercard.jpg)
