# AlertDialog — Base behavior

## Context

The headless example tracks the pending decision and its allowed actions without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description](../../../design/explorer-review/reference/light/04-alertdialog.jpg)](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A destructive confirmation protects my draft. I choose Cancel. Check that the confirmation closes once and my draft remains.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I choose Cancel. The confirmation closes once and my draft remains.
- L2. When I choose Close while the action is blocked, Sync in progress stays open without closing the dialog.

## Invariants

- I1. A blocked choice never commits the destructive action.

## Scenarios

```gherkin
Feature: AlertDialog — Base behavior
  Rule: A blocked choice never commits the destructive action
    Scenario: Keep control of a destructive choice
      Given a destructive confirmation protects my draft
      When I choose Cancel
      Then the confirmation closes once and my draft remains

    Scenario: I open Close During Sync while synchronization continues
      Given I open Close During Sync while synchronization continues
      When I choose Close while the action is blocked
      Then Sync in progress stays open without closing the dialog

    Scenario: Use the Base showcase for AlertDialog
      Given Delete project is open
      When I choose Cancel
      Then Acme Studio remains and no deletion occurs
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Keep the Base project example separate from the gallery. Check both veto paths.
Close rejects completion. Wait, Escape and the close cross reject cancellation. No path commits a change.
