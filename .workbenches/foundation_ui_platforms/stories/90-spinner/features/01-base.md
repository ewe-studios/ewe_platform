# Spinner — Base behavior

## Context

The headless example tracks the active task and its loading status without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Color, Custom size, Icon, Easing](../../../design/explorer-review/reference/light/70-spinner.jpg)](../../../design/explorer-review/reference/light/70-spinner.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A named task is idle. The task starts loading. Check that one announcement identifies the busy task.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. The task starts loading. One announcement identifies the busy task.
- L2. When the animation repeats without a task change, no additional start announcement occurs.

## Invariants

- I1. A change of icon cannot start another task.

## Scenarios

```gherkin
Feature: Spinner — Base behavior
  Rule: A change of icon cannot start another task
    Scenario: Recognize an ongoing task
      Given a named task is idle
      When the task starts loading
      Then one announcement identifies the busy task

    Scenario: The task has already announced its start
      Given the task has already announced its start
      When the animation repeats without a task change
      Then no additional start announcement occurs
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
