# Alert — Styled component

## Context

The themed view shows visible notices. Keep the dismissal count outside the page.
Use the [Kit size and visual checks](../checks/04-acceptance/visuals.md).

<!-- story-kit-preview-start -->
[![Light theme. Default, Variants, Banner, Custom icon heading and description](../../../design/explorer-review/reference/light/03-alert.jpg)](../../../design/explorer-review/reference/light/03-alert.jpg)

Light theme. Default, Variants, Banner, Custom icon heading and description. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The overlap and payment notices are visible. I compare a calendar alert with the payment error. Check that the calendar icon accompanies the overlap title and the error keeps its own message.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare a calendar alert with the payment error. The calendar icon accompanies the overlap title and the error keeps its own message.
- L2. Only Scheduled maintenance and reporting have a trailing Close button.

## Invariants

- I1. Each close action affects only its own banner.

## Scenarios

```gherkin
Feature: Alert — Styled component
  Rule: Each close action affects only its own banner
    Scenario: Compare the calendar and payment icons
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

[Kit visual references](../research/01-source.md#reference-images)
