# History — Base behavior

## Context

The headless example tracks the current entry and its remaining history without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Actions

I have returned to A after visiting B. I open C. Check that C becomes current and Forward becomes unavailable.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I open C. C becomes current and Forward becomes unavailable.
- L2. When I make a new edit after undo, Redo cannot restore the abandoned changes.

## Invariants

- I1. A new branch excludes all abandoned forward entries.

## Scenarios

```gherkin
Feature: History — Base behavior
  Rule: A new branch excludes all abandoned forward entries
    Scenario: Return to a previous entry
      Given I have returned to A after visiting B
      When I open C
      Then C becomes current and Forward becomes unavailable

    Scenario: I undo two grouped changes
      Given I undo two grouped changes
      When I make a new edit after undo
      Then Redo cannot restore the abandoned changes
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
