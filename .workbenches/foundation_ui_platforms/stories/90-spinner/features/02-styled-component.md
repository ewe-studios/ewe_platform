# Spinner — Styled component

## Context

The themed view presents the active task and its loading status. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Custom size, Icon, Easing](../../../design/explorer-review/reference/light/70-spinner.jpg)](../../../design/explorer-review/reference/light/70-spinner.jpg)

Light theme. Default, Color, Custom size, Icon, Easing. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The task is already busy. I replace the default spinning icon with LoaderCircle. Check that the circular icon rotates and the same task name remains.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I replace the default spinning icon with LoaderCircle. The circular icon rotates and the same task name remains.
- L2. When I change the easing curve, the status name stays unchanged.

## Invariants

- I1. A change of icon cannot start another task.

## Scenarios

```gherkin
Feature: Spinner — Styled component
  Rule: A change of icon cannot start another task
    Scenario: Recognize an ongoing task
      Given the task is already busy
      When I replace the default spinning icon with LoaderCircle
      Then the circular icon rotates and the same task name remains

    Scenario: A task is already busy
      Given a task is already busy
      When I change the easing curve
      Then the status name stays unchanged
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Changing spinner speed leaves the task name unchanged

    Scenario: Change rotation speed during an active upload
      Given the application spinner shows "Uploading" while one task is busy
      When I change the rotation speed to a different supported speed
      Then the spinner uses the new speed
      And the status still shows "Uploading"
      And no additional task starts
```
<!-- supplemental-cases-end -->

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
