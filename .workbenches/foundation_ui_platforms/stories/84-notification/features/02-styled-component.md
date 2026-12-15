# Notification — Styled component

## Context

The themed view presents the task key and its active notice. These scenarios describe proposed Foundation outcomes.

## Actions

Connection unstable and Request failed are visible. I compare the two titles. Check that the warning and error have distinct icons next to their titles.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare the two titles. The warning and error have distinct icons next to their titles.
- L2. When I repeat its key, no second card for that key appears.

## Invariants

- I1. Each task key identifies at most one visible notice.

## Scenarios

```gherkin
Feature: Notification — Styled component
  Rule: Each task key identifies at most one visible notice
    Scenario: Distinguish task notices
      Given Connection unstable and Request failed are visible
      When I compare the two titles
      Then the warning and error have distinct icons next to their titles

    Scenario: One task already has a visible notice
      Given one task already has a visible notice
      When I repeat its key
      Then no second card for that key appears
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 48-notification-page2](../../../design/explorer-review/reference/light/48-notification-page2.jpg) · [light 48-notification](../../../design/explorer-review/reference/light/48-notification.jpg)
