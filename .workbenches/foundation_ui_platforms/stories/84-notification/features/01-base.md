# Notification — Base behavior

## Context

The headless example tracks the task key and its active notice without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial)](../../../design/explorer-review/reference/light/48-notification.jpg)](../../../design/explorer-review/reference/light/48-notification.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

My dialog has focus and tasks A and B each have a notice. I send another notice for A. Check that one notice remains for each task and the dialog keeps focus.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I send another notice for A. One notice remains for each task and the dialog keeps focus.
- L2. When the same cancellation arrives again, the task produces only one cancellation announcement.

## Invariants

- I1. Each task key identifies at most one visible notice.

## Scenarios

```gherkin
Feature: Notification — Base behavior
  Rule: Each task key identifies at most one visible notice
    Scenario: Distinguish task notices
      Given my dialog has focus and tasks A and B each have a notice
      When I send another notice for A
      Then one notice remains for each task and the dialog keeps focus

    Scenario: A task has announced cancellation
      Given a task has announced cancellation
      When the same cancellation arrives again
      Then the task produces only one cancellation announcement
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

## Visibility and delivery

The newest active entries fill the limit across placements. An entry can remain visible during its exit.
Replacing a key moves it to the newest position. A hidden entry can return when the limit increases.
Cancellation and dialog focus are separate Foundation checks. The Kit gallery does not supply these inputs.

```gherkin
Feature: Visible notification order
  Rule: Only the newest active entries fill the limit
    Scenario: Replace the older key
      Given B is newer than A with a limit of two
      When I repeat A
      Then A becomes newest and B stays visible

    Scenario: Reduce the visible limit
      Given A is newer than B with a limit of two
      When I lower the limit to one
      Then I see only A

    Scenario: Restore the hidden notice
      Given A is visible and B is hidden by the limit of one
      When I restore the limit to two
      Then I see A and B once each

    Scenario: Preserve a different persistent entry
      Given a Lifecycle notice and a manual notice are visible
      When I dismiss the manual type
      Then only the Lifecycle notice remains

    Scenario: Repeat manual dismissal
      Given only the Lifecycle notice remains after manual dismissal
      When I dismiss the manual type again
      Then only the Lifecycle notice remains
  ```
