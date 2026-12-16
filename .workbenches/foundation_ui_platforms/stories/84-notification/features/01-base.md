# Notification — Base behavior

## Context

The headless example tracks the task key and its active notice without a visual theme. These scenarios describe proposed Foundation outcomes.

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
      Given I send A then B with a limit of two
      When I repeat A and lower the limit to one
      Then I see only A
      When I restore the limit to two
      Then I see A and B once each

    Scenario: Preserve a different persistent entry
      Given I open a Lifecycle notice and a manual notice
      When I dismiss the manual type twice
      Then only the Lifecycle notice remains
  ```
