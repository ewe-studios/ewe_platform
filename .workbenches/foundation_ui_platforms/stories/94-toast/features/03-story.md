# Toast — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

The Notification images show the triggers. Read their labels separately from the transient messages.

[Related Kit page](../../84-notification/features/03-story.md) · [Page measurements](../../84-notification/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![toast in the Kit gallery, 48-notification with light theme](../../../design/explorer-review/reference/light/48-notification.jpg)

![toast in the Kit gallery, 48-notification-page2 with light theme](../../../design/explorer-review/reference/light/48-notification-page2.jpg)
<!-- shared-kit-end -->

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

[Kit visual references](../research/01-source.md#reference-images)
