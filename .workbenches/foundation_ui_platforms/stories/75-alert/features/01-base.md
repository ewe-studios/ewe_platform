# Alert — Base behavior

## Context

The headless example tracks banner visibility and dismissal count without a visual theme. The input and count belong to this fixture. Neither appears in the Kit gallery.

## Actions

A closable banner appears above a focused input. I dismiss the banner. Check that the banner closes once and the input keeps focus.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I dismiss the banner. The banner closes once and the input keeps focus.
- L2. When I try to close the absent banner again, the close count stays at one.

## Invariants

- I1. Each close action affects only its own banner.

## Scenarios

```gherkin
Feature: Alert — Base behavior
  Rule: Each close action affects only its own banner
    Scenario: Dismiss a banner
      Given a closable banner appears above a focused input
      When I dismiss the banner
      Then the banner closes once and the input keeps focus

    Scenario: The banner has already closed
      Given the banner has already closed
      When I try to close the absent banner again
      Then the close count stays at one
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
