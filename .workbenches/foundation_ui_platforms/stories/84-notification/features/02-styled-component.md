# Notification — Styled component

## Context

The themed view presents the task key and its active notice. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial)](../../../design/explorer-review/reference/light/48-notification.jpg)](../../../design/explorer-review/reference/light/48-notification.jpg)

Light theme. Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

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

[Kit visual references](../research/01-source.md#reference-images)

## Message geometry

Use the [section measurements and card styles](../checks/04-acceptance/visuals.md).
Align the type symbol with the first line. Plain notices omit this symbol.
Keep the action beside the body. Reveal Close on hover at the upper trailing corner.

```gherkin
Feature: Distinguish plain and typed notices
  Rule: Only typed notices use a type symbol
    Scenario: Compare the two groups
      Given I have separate captures of each notice from Types and Title and description
      When I compare the captures in Info, Success, Warning and Error order
      Then I see Info, CircleCheck, TriangleAlert and CircleX in that order for each group
      And only the second group adds titles

    Scenario: Avoid a false status
      Given I open Default
      When I choose Show Notification
      Then I see “This is a notification.” without a type icon or title
  ```
