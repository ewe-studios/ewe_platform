# Progress — Base behavior

## Context

The headless example tracks the upload and its reported value without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Upload, Circular](../../../design/explorer-review/reference/light/53-progress.jpg)](../../../design/explorer-review/reference/light/53-progress.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

An upload reports progress as a percentage. The upload reports 125 percent. Check that the reported value stops at 100 percent.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. The upload reports 125 percent. The reported value stops at 100 percent.
- L2. When the upload switches to an unknown duration, the task reports no numeric value.

## Invariants

- I1. A task without a known value exposes no percentage.

## Scenarios

```gherkin
Feature: Progress — Base behavior
  Rule: A task without a known value exposes no percentage
    Scenario: Read upload progress
      Given an upload reports progress as a percentage
      When the upload reports 125 percent
      Then the reported value stops at 100 percent

    Scenario: The upload previously reported 60 percent
      Given the upload previously reported 60 percent
      When the upload switches to an unknown duration
      Then the task reports no numeric value

    Scenario: Use the Base showcase for Progress
      Given Uploading assets and Optimizing bundle report progress
      When I read both task values
      Then their values are 68 and 32 percent respectively
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
