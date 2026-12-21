# Popover — Base behavior

## Context

The headless example tracks the trigger and its temporary form without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A form opens from a focused trigger. I dismiss the form from inside. Check that focus returns to the trigger.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I dismiss the form from inside. Focus returns to the trigger.
- L2. When I move focus outside before the form closes, the outside control keeps focus.

## Invariants

- I1. Dismissing the form cannot submit its data.

## Scenarios

```gherkin
Feature: Popover — Base behavior
  Rule: Dismissing the form cannot submit its data
    Scenario: Close a temporary form
      Given a form opens from a focused trigger
      When I dismiss the form from inside
      Then focus returns to the trigger

    Scenario: A form opens above another control
      Given a form opens above another control
      When I move focus outside before the form closes
      Then the outside control keeps focus

    Scenario: Use the Base showcase for Popover
      Given Workspace access is open
      When I choose Done
      Then Open Popover regains focus
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

Workspace access, Done and Open Popover belong only to the Base showcase. The gallery form uses Submit.
