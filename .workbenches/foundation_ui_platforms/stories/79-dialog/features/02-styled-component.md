# Dialog — Styled component

## Context

The themed view presents the stack of forms and their opening controls. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading](../../../design/explorer-review/reference/light/23-dialog.jpg)](../../../design/explorer-review/reference/light/23-dialog.jpg)

Light theme. Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The form has more content than fits. I scroll to the bottom of the dialog. Check that the final content and the Cancel and Confirm buttons are reachable.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I scroll to the bottom of the dialog. The final content and the Cancel and Confirm buttons are reachable.
- L2. When I open Dialog without Title, the body appears without a blank heading.

## Invariants

- I1. Only the top dialog can accept dismissal.

## Scenarios

```gherkin
Feature: Dialog — Styled component
  Rule: Only the top dialog can accept dismissal
    Scenario: Cancel a form without losing work
      Given the form has more content than fits
      When I scroll to the bottom of the dialog
      Then the final content and the Cancel and Confirm buttons are reachable

    Scenario: The dialog has no title
      Given the dialog has no title
      When I open Dialog without Title
      Then the body appears without a blank heading
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Dialog details

[Check each section and icon](../checks/04-acceptance/visuals.md). Keep the narrow footer actions equal.
Constrain the table and readme to their own scroll areas.
