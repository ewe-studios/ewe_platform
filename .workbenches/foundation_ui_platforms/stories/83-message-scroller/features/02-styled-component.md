# MessageScroller — Styled component

## Context

The themed view presents the conversation and its visible row. These scenarios describe proposed Foundation outcomes.

## Actions

The last reply is growing. I scroll away from the latest reply during a stream. Check that the jump button appears without covering the current text.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I scroll away from the latest reply during a stream. The jump button appears without covering the current text.
- L2. When I inspect the empty view, no jump target points to a missing message.

## Invariants

- I1. Only a request to follow can move a reader away from an earlier row.

## Scenarios

```gherkin
Feature: MessageScroller — Styled component
  Rule: Only a request to follow can move a reader away from an earlier row
    Scenario: Read earlier replies during a stream
      Given the last reply is growing
      When I scroll away from the latest reply during a stream
      Then the jump button appears without covering the current text

    Scenario: The conversation has no messages
      Given the conversation has no messages
      When I inspect the empty view
      Then no jump target points to a missing message
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 46-messagescroller-page2](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg) · [light 46-messagescroller](../../../design/explorer-review/reference/light/46-messagescroller.jpg)
