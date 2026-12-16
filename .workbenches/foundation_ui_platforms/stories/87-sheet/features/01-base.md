# Sheet — Base behavior

## Context

The headless example tracks the open panel and its logical edge without a visual theme. These scenarios describe proposed Foundation outcomes.

## Actions

An end sheet opens from a settings button. I press Escape inside the sheet. Check that the sheet closes once and the settings button regains focus.

## Scope

The base requests closure before it sends the close notification. The host supplies the content and placement.

## Laws

- L1. I press Escape inside the sheet. The sheet closes once and the settings button regains focus.
- L2. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

## Invariants

- I1. The sheet keeps the same opener across direction changes.

## Scenarios

```gherkin
Feature: Sheet — Base behavior
  Rule: The sheet keeps the same opener across direction changes
    Scenario: Close a side panel
      Given an end sheet opens from a settings button
      When I press Escape inside the sheet
      Then the sheet closes once and the settings button regains focus

    Scenario: A sheet blocks backdrop dismissal
      Given a sheet blocks backdrop dismissal
      When I press the backdrop with overlay dismissal disabled
      Then the sheet remains open

    Scenario: Ignore a press in the title bar
      Given the overlay permits dismissal below the title bar
      When I press inside the title bar
      Then the host receives no close request or notification

    Scenario: Use the Base showcase for Sheet
      Given I open Settings from Open settings
      And I see Workspace name, Acme Studio and Notifications  ·  Enabled
      And I read “Update the workspace preferences for your team.”
      When I choose Done
      Then the panel closes once and focus returns to Open settings
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
