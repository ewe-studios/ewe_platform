# Toast — Gallery acceptance

## Context

This example shares `NotificationStory`. Kit has no dedicated `ToastStory` registration. Use Keyed as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

A keyed notice has remained visible while paused beyond its delay. I resume the stack. Check that the notice expires after its remaining time.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I resume the stack. The notice expires after its remaining time.
- L2. When the expiry time passes while the stack stays paused, the notice does not disappear.

## Invariants

- I1. Paused time never consumes the remaining delay.

## Scenarios

```gherkin
Feature: Toast — Gallery acceptance
  Rule: Paused time never consumes the remaining delay
    Scenario: Pause a temporary notice
      Given a keyed notice has remained visible while paused beyond its delay
      When I resume the stack
      Then the notice expires after its remaining time

    Scenario: I pause a notice before it expires
      Given I pause a notice before it expires
      When the expiry time passes while the stack stays paused
      Then the notice does not disappear
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 48-notification-page2](../../../design/explorer-review/reference/light/48-notification-page2.jpg) · [light 48-notification](../../../design/explorer-review/reference/light/48-notification.jpg)
