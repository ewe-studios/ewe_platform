# Alert — Base behavior

## Context

The headless example tracks banner visibility and dismissal count without a visual theme. The input and count belong to this fixture. Neither appears in the Kit gallery.

<!-- story-kit-preview-start -->
[![Light theme. Default, Variants, Banner, Custom icon heading and description](../../../design/explorer-review/reference/light/03-alert.jpg)](../../../design/explorer-review/reference/light/03-alert.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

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

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Repeating a close action for an absent banner has no effect

    Scenario: Close the same reporting banner twice
      Given the reporting and desktop update banners are visible
      And the application close count is zero
      When I close the reporting banner
      And I dispatch the close action again for the same reporting banner
      Then the reporting banner stays absent
      And the desktop update banner stays visible
      And the application close count is one
```
<!-- supplemental-cases-end -->

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
