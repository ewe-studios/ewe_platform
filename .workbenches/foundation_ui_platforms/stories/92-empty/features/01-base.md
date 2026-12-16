# Empty — Base behavior

## Context

The page owns the filter. It compares lowercase names with the lowercase query.

## Actions

Clear the field and type Archive. Clear the field and type wEb.

## Scope

Use the [18 gallery cases](../checks/04-acceptance/gallery.feature) for exact text and actions.

## Laws

- L1. Archive removes every row and wEb matches only Website.

## Invariants

- I1. A search never changes the project in Default.

## Scenarios

```gherkin
Feature: Empty — Base behavior
  Rule: Each example keeps its own state
    Scenario: No project matches Archive
      Given I open Empty with Archive in Search
      When I clear the field and type Archive
      Then No projects found replaces every row

    Scenario: Mixed case matches a substring
      Given I open Empty with Archive in Search
      When I clear the field and type wEb
      Then only Website remains
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
