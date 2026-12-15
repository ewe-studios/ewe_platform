# Spinner — Styled component

## Context

The themed view presents the active task and its loading status. These scenarios describe proposed Foundation outcomes.

## Actions

The task is already busy. I replace the default spinning icon with LoaderCircle. Check that the circular icon rotates and the same task name remains.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I replace the default spinning icon with LoaderCircle. The circular icon rotates and the same task name remains.
- L2. When I change the rotation speed, the status name stays unchanged.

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
      When I change the rotation speed
      Then the status name stays unchanged
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 70-spinner](../../../design/explorer-review/reference/light/70-spinner.jpg)
