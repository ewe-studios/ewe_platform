# Empty — Base behavior

## Context

The headless example tracks the query and the matching projects without a visual theme. These scenarios describe proposed Foundation outcomes.

## Actions

A list has a selected project. I enter a query with no matches. Check that selection clears and Next has no target.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I enter a query with no matches. Selection clears and Next has no target.
- L2. When I try Next with no matching rows, no previous project opens.

## Invariants

- I1. An empty result cannot retain a selected project.

## Scenarios

```gherkin
Feature: Empty — Base behavior
  Rule: An empty result cannot retain a selected project
    Scenario: Recover from an empty search
      Given a list has a selected project
      When I enter a query with no matches
      Then selection clears and Next has no target

    Scenario: The search has no results
      Given the search has no results
      When I try Next with no matching rows
      Then no previous project opens
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
