# Alert — Styled component

## Context

The themed view presents banner visibility and dismissal count. These scenarios describe proposed Foundation outcomes.

## Actions

The overlap and payment notices are visible. I compare a calendar alert with the payment error. Check that the calendar icon accompanies the overlap title and the error keeps its own message.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare a calendar alert with the payment error. The calendar icon accompanies the overlap title and the error keeps its own message.
- L2. When I inspect its controls, no close button appears for that notice.

## Invariants

- I1. Each close action affects only its own banner.

## Scenarios

```gherkin
Feature: Alert — Styled component
  Rule: Each close action affects only its own banner
    Scenario: Dismiss a banner
      Given the overlap and payment notices are visible
      When I compare a calendar alert with the payment error
      Then the calendar icon accompanies the overlap title and the error keeps its own message

    Scenario: The update notice has no close action
      Given the update notice has no close action
      When I inspect its controls
      Then no close button appears for that notice
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[dark 03-alert](../../../design/explorer-review/reference/dark/03-alert.jpg) · [light 03-alert-page2](../../../design/explorer-review/reference/light/03-alert-page2.jpg) · [light 03-alert](../../../design/explorer-review/reference/light/03-alert.jpg)
