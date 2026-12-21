# Dialog — Base behavior

## Context

The headless example tracks the stack of forms and their opening controls without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Custom actions, Scrollable, Data table, Without title, Padding, Custom style, Custom content heading](../../../design/explorer-review/reference/light/23-dialog.jpg)](../../../design/explorer-review/reference/light/23-dialog.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A form opens above my existing draft. I cancel the form. Check that the original draft remains and focus returns to the opener.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I cancel the form. The original draft remains and focus returns to the opener.
- L2. When I press Escape with keyboard dismissal disabled, the form stays open and Cancel remains available.

## Invariants

- I1. Only the top dialog can accept dismissal.

## Scenarios

```gherkin
Feature: Dialog — Base behavior
  Rule: Only the top dialog can accept dismissal
    Scenario: Cancel a form without losing work
      Given a form opens above my existing draft
      When I cancel the form
      Then the original draft remains and focus returns to the opener

    Scenario: The form blocks Escape
      Given the form blocks Escape
      When I press Escape with keyboard dismissal disabled
      Then the form stays open and Cancel remains available

    Scenario: Use the Base showcase for Dialog
      Given Edit profile is open
      When I choose Cancel
      Then focus returns to Edit profile without saving
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

## Dialog details

Track the opener for each layer. Other Dialog returns focus to Open Other Dialog.
Keep the outer draft separate from the form. Only Confirm changes the greeting.
